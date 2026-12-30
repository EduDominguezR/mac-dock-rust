use crate::setup_plan::{self, AutoStartState, RegKind};
use macdock_native::{registry, shell_com};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\MacDockRust";
const MENU: &[(&str, &str)] = &[
    ("MacDock.lnk", ""),
    ("Desinstalar MacDock.lnk", "--uninstall"),
    ("Finder de MacDock.lnk", "--finder"),
];

pub struct Paths {
    pub data: PathBuf,
    pub startup: PathBuf,
    pub programs: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registration {
    digest: String,
    kib: u32,
}

pub trait Backend {
    fn paths(&self) -> &Paths;
    fn registration(&self) -> io::Result<Option<Registration>>;
    fn register(&mut self, value: Option<&Registration>) -> io::Result<()>;
    fn read_link(&self, path: &Path) -> Option<(String, String)>;
    fn create_link(&self, path: &Path, target: &Path, args: &str) -> io::Result<()>;
}

pub struct Windows(pub Paths);

impl Windows {
    pub fn for_user(data: PathBuf) -> io::Result<Self> {
        Ok(Self(Paths {
            data,
            startup: macdock_native::startup_folder()
                .ok_or_else(|| io::Error::other("No se encontró la carpeta Inicio de Windows."))?,
            programs: macdock_native::programs_folder()
                .ok_or_else(|| io::Error::other("No se encontró el menú Inicio de Windows."))?,
        }))
    }

    fn values(&self, record: &Registration) -> Vec<(String, RegKind, String)> {
        let dir = self.0.data.to_string_lossy();
        let mut values = setup_plan::uninstall_values(&dir, u64::from(record.kib) * 1024);
        for (name, _, text) in &mut values {
            if name == "MacDockSha256" {
                text.clone_from(&record.digest);
            } else if name == "DisplayName" {
                *text = "MacDock (Rust)".to_owned();
            }
        }
        values
    }
}

impl Backend for Windows {
    fn paths(&self) -> &Paths {
        &self.0
    }

    fn registration(&self) -> io::Result<Option<Registration>> {
        if registry::hkcu_key_counts(KEY)?.is_none() {
            return Ok(None);
        }
        let dir = self.0.data.to_string_lossy();
        let owns = |name, expected| {
            registry::read_hkcu_string(KEY, name)
                .is_some_and(|value| setup_plan::same_path(&value, expected))
        };
        if !owns("InstallLocation", &dir)
            || !owns("UninstallString", &setup_plan::uninstall_command(&dir))
        {
            return Err(io::Error::other(
                "Se conservó una entrada de desinstalación no reconocida.",
            ));
        }
        let digest = registry::read_hkcu_string(KEY, "MacDockSha256")
            .filter(|value| value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit()))
            .ok_or_else(|| io::Error::other("Falta el SHA-256 del ejecutable instalado."))?;
        let kib = registry::read_hkcu_dword(KEY, "EstimatedSize")
            .unwrap_or(0)
            .max(0) as u32;
        Ok(Some(Registration { digest, kib }))
    }

    fn register(&mut self, value: Option<&Registration>) -> io::Result<()> {
        let empty = Registration {
            digest: String::new(),
            kib: 0,
        };
        let rows = self.values(value.unwrap_or(&empty));
        for (name, kind, text) in rows {
            let ok = if value.is_none() {
                registry::delete_hkcu_value(KEY, &name)
            } else {
                match kind {
                    RegKind::String => registry::write_hkcu_text_create(KEY, &name, &text),
                    RegKind::DWord => text
                        .parse()
                        .is_ok_and(|v| registry::write_hkcu_dword_create(KEY, &name, v)),
                }
            };
            if !ok {
                return Err(io::Error::other(format!(
                    "No se pudo actualizar {name} en el registro."
                )));
            }
        }
        if value.is_none() {
            registry::delete_hkcu_empty_key(KEY)?;
        }
        Ok(())
    }

    fn read_link(&self, path: &Path) -> Option<(String, String)> {
        shell_com::read_lnk(path).map(|(target, args, _)| (target, args))
    }

    fn create_link(&self, path: &Path, target: &Path, args: &str) -> io::Result<()> {
        if shell_com::create_lnk(path, target, Some(args)) {
            Ok(())
        } else {
            Err(io::Error::other(format!(
                "No se pudo crear el acceso directo: {}",
                path.display()
            )))
        }
    }
}

fn reject_links(path: &Path) -> io::Result<()> {
    if !path.is_absolute() {
        return Err(io::Error::other("Se requiere una ruta absoluta."));
    }
    for entry in path.ancestors() {
        match fs::symlink_metadata(entry) {
            Ok(info) if info.file_attributes() & 0x400 != 0 => {
                return Err(io::Error::other(format!(
                    "Se conservó una ruta enlazada: {}",
                    entry.display()
                )));
            }
            Ok(_) => {}
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(err),
        }
    }
    Ok(())
}

fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    reject_links(path)?;
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}

fn staged(
    parent: &Path,
    extension: &str,
    write: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<PathBuf> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let name = format!(
        ".macdock-{}-{}.{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed),
        extension
    );
    let path = parent.join(name);
    OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&path)?;
    if let Err(err) = write(&path) {
        let _ = fs::remove_file(&path);
        return Err(err);
    }
    Ok(path)
}

fn put(path: &Path, bytes: Option<&[u8]>) -> io::Result<()> {
    reject_links(path)?;
    let Some(bytes) = bytes else {
        return match fs::remove_file(path) {
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        };
    };
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("Ruta de destino incompleta."))?;
    fs::create_dir_all(parent)?;
    let temp = staged(parent, "tmp", |temp| {
        let mut file = OpenOptions::new().write(true).open(temp)?;
        file.write_all(bytes)?;
        file.sync_all()
    })?;
    let result = fs::rename(&temp, path);
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

#[derive(Default)]
struct Changes(Vec<(PathBuf, Option<Vec<u8>>)>);

impl Changes {
    fn put(&mut self, path: &Path, old: Option<Vec<u8>>, bytes: Option<&[u8]>) -> io::Result<()> {
        put(path, bytes)?;
        self.0.push((path.to_owned(), old));
        Ok(())
    }

    fn rollback(self, error: io::Error) -> io::Error {
        let errors: Vec<_> = self
            .0
            .into_iter()
            .rev()
            .filter_map(|(path, original)| {
                put(&path, original.as_deref())
                    .err()
                    .map(|e| format!("{}: {e}", path.display()))
            })
            .collect();
        if errors.is_empty() {
            error
        } else {
            io::Error::other(format!(
                "{error}; no se pudo restaurar {}",
                errors.join("; ")
            ))
        }
    }
}

fn link_points_to(backend: &impl Backend, path: &Path, target: &Path, args: &str) -> bool {
    backend.read_link(path).is_some_and(|(actual, arguments)| {
        setup_plan::same_path(&actual, &target.to_string_lossy()) && arguments == args
    })
}

fn update_link(
    backend: &impl Backend,
    changes: &mut Changes,
    path: &Path,
    target: &Path,
    args: &str,
    enabled: bool,
    replace: bool,
) -> io::Result<()> {
    let old = read(path)?;
    let owns = old.is_some() && link_points_to(backend, path, target, args);
    if !enabled {
        return if owns || (replace && old.is_some()) {
            changes.put(path, old, None)
        } else {
            Ok(())
        };
    }
    if owns {
        return Ok(());
    }
    if old.is_some() && !replace {
        return Err(io::Error::other(format!(
            "Se conservó un acceso directo existente: {}",
            path.display()
        )));
    }
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("Ruta de acceso directo incompleta."))?;
    fs::create_dir_all(parent)?;
    let temp = staged(parent, "lnk", |temp| {
        backend.create_link(temp, target, args)
    })?;
    let bytes = fs::read(&temp);
    fs::remove_file(&temp)?;
    changes.put(path, old, Some(&bytes?))
}

pub fn startup_status(backend: &impl Backend, executable: &Path) -> io::Result<AutoStartState> {
    let path = backend.paths().startup.join("MacDock.lnk");
    Ok(if read(&path)?.is_none() {
        AutoStartState::Disabled
    } else if link_points_to(backend, &path, executable, "") {
        AutoStartState::Enabled
    } else {
        AutoStartState::Stale
    })
}

pub fn set_startup(backend: &impl Backend, executable: &Path, enabled: bool) -> io::Result<()> {
    update_link(
        backend,
        &mut Changes::default(),
        &backend.paths().startup.join("MacDock.lnk"),
        executable,
        "",
        enabled,
        true,
    )
}

fn hash(bytes: &[u8]) -> String {
    use macdock_media::sha256::{bit_converter_string, sha256};
    bit_converter_string(&sha256(bytes))
}

fn finish(
    backend: &mut impl Backend,
    changes: Changes,
    old: Option<&Registration>,
    new: Option<&Registration>,
) -> io::Result<()> {
    if let Err(error) = backend.register(new) {
        let error = match backend.register(old) {
            Ok(()) => error,
            Err(restore) => io::Error::other(format!(
                "{error}; no se pudo restaurar el registro: {restore}"
            )),
        };
        return Err(changes.rollback(error));
    }
    Ok(())
}

pub fn install(backend: &mut impl Backend, source: &Path, startup: bool) -> io::Result<()> {
    let exe = backend.paths().data.join("MacDock.exe");
    let registration = backend.registration()?;
    let bytes = fs::read(source)?;
    let old = read(&exe)?;
    let digest = hash(&bytes);
    if old.as_deref().is_some_and(|old| {
        old != bytes
            && !registration
                .as_ref()
                .is_some_and(|record| record.digest.eq_ignore_ascii_case(&hash(old)))
    }) {
        return Err(io::Error::other(
            "Se conservó un MacDock.exe no reconocido en la carpeta de destino.",
        ));
    }
    let mut changes = Changes::default();
    let result = (|| {
        if old.as_deref() != Some(bytes.as_slice()) {
            changes.put(&exe, old, Some(&bytes))?;
        }
        for (name, args) in MENU {
            update_link(
                backend,
                &mut changes,
                &backend.paths().programs.join(name),
                &exe,
                args,
                true,
                false,
            )?;
        }
        update_link(
            backend,
            &mut changes,
            &backend.paths().startup.join("MacDock.lnk"),
            &exe,
            "",
            startup,
            false,
        )
    })();
    if let Err(error) = result {
        return Err(changes.rollback(error));
    }
    let new = Registration {
        digest,
        kib: setup_plan::estimated_size_kb(bytes.len() as u64),
    };
    finish(backend, changes, registration.as_ref(), Some(&new))
}

pub fn uninstall(backend: &mut impl Backend, running: &Path) -> io::Result<bool> {
    let exe = backend.paths().data.join("MacDock.exe");
    let registration = backend.registration()?.ok_or_else(|| {
        io::Error::other("No se encontró una instalación de MacDock Rust para este usuario.")
    })?;
    let bytes = read(&exe)?;
    let can_delete = !setup_plan::same_path(&exe.to_string_lossy(), &running.to_string_lossy())
        && bytes
            .as_ref()
            .is_some_and(|bytes| registration.digest.eq_ignore_ascii_case(&hash(bytes)));
    let remaining = bytes.is_some() && !can_delete;
    let mut changes = Changes::default();
    let result = (|| {
        for (name, args) in MENU {
            update_link(
                backend,
                &mut changes,
                &backend.paths().programs.join(name),
                &exe,
                args,
                false,
                false,
            )?;
        }
        update_link(
            backend,
            &mut changes,
            &backend.paths().startup.join("MacDock.lnk"),
            &exe,
            "",
            false,
            false,
        )?;
        if can_delete {
            changes.put(&exe, bytes, None)?;
        }
        Ok(())
    })();
    if let Err(error) = result {
        return Err(changes.rollback(error));
    }
    finish(backend, changes, Some(&registration), None)?;
    Ok(remaining)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Sandbox {
        root: PathBuf,
        paths: Paths,
        registration: Option<Registration>,
        fail_registration: bool,
    }

    impl Sandbox {
        fn new(case: &str) -> Self {
            let root = std::env::temp_dir()
                .join(format!("MacDock instalación {} {case}", std::process::id()));
            fs::create_dir(&root).unwrap();
            Self {
                paths: Paths {
                    data: root.join("Datos del usuario"),
                    startup: root.join("Arranque"),
                    programs: root.join("Menú Inicio"),
                },
                root,
                registration: None,
                fail_registration: false,
            }
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    impl Backend for Sandbox {
        fn paths(&self) -> &Paths {
            &self.paths
        }
        fn registration(&self) -> io::Result<Option<Registration>> {
            Ok(self.registration.clone())
        }
        fn register(&mut self, value: Option<&Registration>) -> io::Result<()> {
            self.registration = value.cloned();
            if std::mem::take(&mut self.fail_registration) {
                return Err(io::Error::other("Registro simulado no disponible."));
            }
            Ok(())
        }
        fn read_link(&self, path: &Path) -> Option<(String, String)> {
            shell_com::read_lnk(path).map(|(target, args, _)| (target, args))
        }
        fn create_link(&self, path: &Path, target: &Path, args: &str) -> io::Result<()> {
            if shell_com::create_lnk(path, target, Some(args)) {
                Ok(())
            } else {
                Err(io::Error::other("No se pudo crear el acceso aislado."))
            }
        }
    }

    #[test]
    fn installs_upgrades_toggles_startup_and_removes_only_owned_files() {
        let mut backend = Sandbox::new("ciclo");
        let source = backend.root.join("Instalar MacDock.exe");
        let exe = backend.paths.data.join("MacDock.exe");
        let user = backend.paths.data.join("config.ini");
        let startup = backend.paths.startup.join("MacDock.lnk");
        fs::write(&source, b"version 1").unwrap();
        install(&mut backend, &source, false).unwrap();
        assert_eq!(fs::read(&exe).unwrap(), b"version 1");
        for (name, args) in MENU {
            assert!(link_points_to(
                &backend,
                &backend.paths.programs.join(name),
                &exe,
                args
            ));
        }
        assert_eq!(
            startup_status(&backend, &exe).unwrap(),
            AutoStartState::Disabled
        );
        fs::write(&user, b"conservar").unwrap();
        install(&mut backend, &source, true).unwrap();
        assert_eq!(
            startup_status(&backend, &exe).unwrap(),
            AutoStartState::Enabled
        );
        set_startup(&backend, &exe, false).unwrap();
        assert!(!startup.exists());
        shell_com::create_lnk(&startup, &source, None);
        assert_eq!(
            startup_status(&backend, &exe).unwrap(),
            AutoStartState::Stale
        );
        set_startup(&backend, &exe, true).unwrap();
        assert_eq!(
            startup_status(&backend, &exe).unwrap(),
            AutoStartState::Enabled
        );
        fs::write(&source, b"version 2").unwrap();
        install(&mut backend, &source, true).unwrap();
        assert_eq!(fs::read(&exe).unwrap(), b"version 2");
        assert_eq!(fs::read(&user).unwrap(), b"conservar");
        let foreign = backend.paths.programs.join("Otro.lnk");
        fs::write(&foreign, b"ajeno").unwrap();
        assert!(!uninstall(&mut backend, &source).unwrap());
        assert!(!exe.exists());
        assert!(!startup.exists());
        for (name, _) in MENU {
            assert!(!backend.paths.programs.join(name).exists());
        }
        assert!(backend.registration.is_none());
        assert_eq!(fs::read(&user).unwrap(), b"conservar");
        assert_eq!(fs::read(&foreign).unwrap(), b"ajeno");
    }

    #[test]
    fn refuses_read_only_updates_and_rolls_back_failed_registration() {
        let mut backend = Sandbox::new("errores");
        let source = backend.root.join("Instalar MacDock.exe");
        let exe = backend.paths.data.join("MacDock.exe");
        fs::write(&source, b"version 1").unwrap();
        backend.fail_registration = true;
        assert!(install(&mut backend, &source, true).is_err());
        assert!(backend.registration.is_none());
        assert!(!exe.exists());
        assert!(!backend.paths.startup.join("MacDock.lnk").exists());
        install(&mut backend, &source, false).unwrap();
        let original = backend.registration.clone();
        fs::write(&source, b"version 2").unwrap();
        let writable = fs::metadata(&exe).unwrap().permissions();
        let mut permissions = writable.clone();
        permissions.set_readonly(true);
        fs::set_permissions(&exe, permissions).unwrap();
        let result = install(&mut backend, &source, true);
        fs::set_permissions(&exe, writable).unwrap();
        assert!(result.is_err());
        assert_eq!(fs::read(&exe).unwrap(), b"version 1");
        assert_eq!(backend.registration, original);
        assert!(uninstall(&mut backend, &exe).unwrap());
        assert!(exe.exists());
    }
}
