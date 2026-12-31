if (-not ('MacDockValidationInput' -as [type])) {
    Add-Type @'
using System;
using System.Runtime.InteropServices;

public static class MacDockValidationInput {
    [DllImport("user32.dll")] public static extern IntPtr OpenInputDesktop(uint flags, bool inherit, uint access);
    [DllImport("user32.dll")] public static extern bool CloseDesktop(IntPtr desktop);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern bool GetUserObjectInformationW(IntPtr handle, int index, System.Text.StringBuilder info, int size, out int needed);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern uint GetGuiResources(IntPtr process, uint flags);
    [DllImport("user32.dll")] static extern IntPtr SendMessageTimeoutW(IntPtr hwnd, uint msg, IntPtr w, IntPtr l, uint flags, uint timeout, out IntPtr result);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern IntPtr SetActiveWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern IntPtr SetFocus(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hwnd, int cmd);
    [DllImport("user32.dll")] public static extern bool AllowSetForegroundWindow(uint pid);
    [DllImport("user32.dll")] public static extern bool AttachThreadInput(uint idAttach, uint idAttachTo, bool attach);
    [DllImport("kernel32.dll")] public static extern uint GetCurrentThreadId();
    [DllImport("kernel32.dll")] static extern IntPtr OpenThread(uint access, bool inherit, uint tid);
    [DllImport("kernel32.dll")] static extern int GetThreadDescription(IntPtr thread, out IntPtr text);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
    [DllImport("kernel32.dll")] static extern IntPtr GetCurrentProcess();
    [DllImport("kernel32.dll")] static extern bool DuplicateHandle(IntPtr source, IntPtr handle, IntPtr target, out IntPtr duplicate, uint access, bool inherit, uint flags);
    [DllImport("kernel32.dll")] static extern UIntPtr VirtualQueryEx(IntPtr process, IntPtr address, out MemoryRegion region, UIntPtr length);
    [DllImport("ntdll.dll")] static extern int NtQueryInformationProcess(IntPtr process, int kind, IntPtr buffer, int length, out int used);
    [DllImport("ntdll.dll")] static extern int NtQueryObject(IntPtr handle, int kind, IntPtr buffer, int length, out int used);
    [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr memory);
    [DllImport("user32.dll", EntryPoint="GetWindowLongPtrW")] static extern IntPtr GetWindowLongPtr(IntPtr hwnd, int index);
    [DllImport("user32.dll", EntryPoint="SetWindowLongPtrW")] static extern IntPtr SetWindowLongPtr(IntPtr hwnd, int index, IntPtr value);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern bool GetCursorPos(out Point point);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out Rect rect);
    [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(Point point);
    [DllImport("user32.dll")] public static extern bool ScreenToClient(IntPtr hwnd, ref Point point);
    [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr hwnd, uint msg, IntPtr w, IntPtr l);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern uint RegisterWindowMessageW(string name);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassNameW(IntPtr hwnd, System.Text.StringBuilder name, int capacity);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowTextW(IntPtr hwnd, System.Text.StringBuilder text, int capacity);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc callback, IntPtr unused);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hwnd);
    delegate bool EnumProc(IntPtr hwnd, IntPtr unused);
    [StructLayout(LayoutKind.Sequential)] public struct Point { public int X, Y; public Point(int x, int y) { X = x; Y = y; } }
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)] struct MemoryRegion {
        public IntPtr Base, Allocation;
        public uint AllocationProtect;
        public UIntPtr Size;
        public uint State, Protect, Type;
    }

    public static uint Owner(IntPtr hwnd) { uint pid; GetWindowThreadProcessId(hwnd, out pid); return pid; }
    public static System.Collections.Generic.SortedDictionary<string, ulong> CommittedRegions(IntPtr process) {
        var counts = new System.Collections.Generic.SortedDictionary<string, ulong>();
        var length = new UIntPtr((uint)Marshal.SizeOf(typeof(MemoryRegion)));
        long address = 0;
        MemoryRegion region;
        while (VirtualQueryEx(process, new IntPtr(address), out region, length) == length) {
            ulong size = region.Size.ToUInt64();
            if (region.State == 0x1000) {
                string kind = region.Type == 0x1000000 ? "Imagen" :
                    region.Type == 0x40000 ? "Mapeada" : region.Type == 0x20000 ? "Privada" : "Otra";
                ulong sum;
                counts.TryGetValue(kind, out sum);
                counts[kind] = sum + size;
            }
            long next = region.Base.ToInt64() + (long)size;
            if (next <= address) break;
            address = next;
        }
        return counts;
    }
    public static System.Collections.Generic.SortedDictionary<string, int> HandleTypes(IntPtr process) {
        if (IntPtr.Size != 8) return null;
        const int snapshotSize = 262144, typeSize = 4096, header = 16, entry = 40;
        var snapshot = Marshal.AllocHGlobal(snapshotSize);
        var type = Marshal.AllocHGlobal(typeSize);
        var names = new System.Collections.Generic.Dictionary<int, string>();
        var histogram = new System.Collections.Generic.SortedDictionary<string, int>();
        try {
            int used;
            if (NtQueryInformationProcess(process, 51, snapshot, snapshotSize, out used) != 0) return null;
            long count = Marshal.ReadInt64(snapshot);
            if (count < 0 || count > (snapshotSize - header) / entry) return null;
            for (int i = 0; i < count; i++) {
                int offset = header + i * entry;
                int index = Marshal.ReadInt32(snapshot, offset + 28);
                string name;
                if (!names.TryGetValue(index, out name)) {
                    IntPtr sample;
                    if (DuplicateHandle(process, Marshal.ReadIntPtr(snapshot, offset), GetCurrentProcess(), out sample, 0, false, 2)) {
                        try {
                            if (NtQueryObject(sample, 2, type, typeSize, out used) == 0) {
                                int length = (ushort)Marshal.ReadInt16(type);
                                IntPtr text = Marshal.ReadIntPtr(type, 8);
                                long relative = text.ToInt64() - type.ToInt64();
                                if (length > 0 && length % 2 == 0 && relative >= 0 && relative <= typeSize - length) {
                                    name = Marshal.PtrToStringUni(text, length / 2);
                                    if (!String.IsNullOrEmpty(name)) names[index] = name;
                                }
                            }
                        } finally { CloseHandle(sample); }
                    }
                    if (String.IsNullOrEmpty(name)) name = "Tipo" + index;
                }
                int total;
                histogram.TryGetValue(name, out total);
                histogram[name] = total + 1;
            }
            return histogram;
        } finally {
            Marshal.FreeHGlobal(type);
            Marshal.FreeHGlobal(snapshot);
        }
    }
    public static string ThreadName(uint tid) {
        IntPtr thread = OpenThread(0x0800, false, tid);
        if (thread == IntPtr.Zero) return "";
        IntPtr text = IntPtr.Zero;
        try {
            return GetThreadDescription(thread, out text) >= 0 && text != IntPtr.Zero
                ? Marshal.PtrToStringUni(text) : "";
        } catch (EntryPointNotFoundException) {
            return "";
        } finally {
            if (text != IntPtr.Zero) LocalFree(text);
            CloseHandle(thread);
        }
    }
    public static bool TryFocusOwned(IntPtr hwnd, uint pid) {
        if (Owner(hwnd) != pid) return false;
        const int exStyle = -20;
        const long noActivate = 0x08000000;
        IntPtr original = GetWindowLongPtr(hwnd, exStyle);
        if ((original.ToInt64() & noActivate) != 0) {
            SetWindowLongPtr(hwnd, exStyle, new IntPtr(original.ToInt64() & ~noActivate));
        }
        AllowSetForegroundWindow(pid);
        IntPtr fg = GetForegroundWindow();
        uint dummy;
        uint fgThread = fg != IntPtr.Zero ? GetWindowThreadProcessId(fg, out dummy) : 0;
        uint myThread = GetCurrentThreadId();
        bool attached = fgThread != 0 && fgThread != myThread
            && AttachThreadInput(myThread, fgThread, true);
        try {
            ShowWindow(hwnd, 5);
            BringWindowToTop(hwnd);
            SetForegroundWindow(hwnd);
            SetActiveWindow(hwnd);
            SetFocus(hwnd);
        } finally {
            if (attached) AttachThreadInput(myThread, fgThread, false);
        }
        return GetForegroundWindow() == hwnd;
    }
    public static bool InputDesktopIsDefault() {
        IntPtr desktop = OpenInputDesktop(0, false, 1);
        if (desktop == IntPtr.Zero) return false;
        try {
            var name = new System.Text.StringBuilder(128);
            int needed;
            return GetUserObjectInformationW(desktop, 2, name, name.Capacity * 2, out needed)
                && String.Equals(name.ToString(), "Default", StringComparison.OrdinalIgnoreCase);
        } finally {
            CloseDesktop(desktop);
        }
    }
    public static bool Responds(IntPtr hwnd) {
        IntPtr result;
        return SendMessageTimeoutW(hwnd, 0, IntPtr.Zero, IntPtr.Zero, 3, 1000, out result) != IntPtr.Zero;
    }
    public static IntPtr OwnedWindow(uint pid, string windowClass) {
        IntPtr result = IntPtr.Zero;
        EnumWindows((hwnd, unused) => {
            if (Owner(hwnd) != pid || !IsWindowVisible(hwnd)) return true;
            var name = new System.Text.StringBuilder(128);
            if (windowClass.Length == 0) {
                GetWindowTextW(hwnd, name, name.Capacity);
                string title = name.ToString();
                if (title != "EDRIONYX" && title != "MacDockWindow") return true;
            } else {
                GetClassNameW(hwnd, name, name.Capacity);
                var actual = name.ToString();
                if (actual != windowClass && !actual.StartsWith(windowClass + "_", StringComparison.Ordinal)) return true;
            }
            result = hwnd;
            return false;
        }, IntPtr.Zero);
        return result;
    }
}
'@
}

function Test-SessionActive {
    if (![MacDockValidationInput]::InputDesktopIsDefault()) { return $false }
    $foreground = [MacDockValidationInput]::GetForegroundWindow()
    if ($foreground -eq [IntPtr]::Zero) { return $false }
    $owner = [MacDockValidationInput]::Owner($foreground)
    $proc = Get-Process -Id $owner -ErrorAction SilentlyContinue
    return ($null -ne $proc -and $proc.ProcessName -notin @('LockApp', 'LogonUI'))
}

function Assert-ValidationSession([string]$ReportDir) {
    if (!(Test-SessionActive)) {
        $message = "NO VERIFICADA (sesión bloqueada o sin escritorio de entrada): $(Get-Date -Format o)"
        if ($ReportDir) {
            Assert-ValidationDataArguments @('--datos', $ReportDir)
            Add-Content -LiteralPath (Join-Path $ReportDir 'sesion.txt') -Value $message -Encoding UTF8
        }
        throw $message
    }
    $foreground = [MacDockValidationInput]::GetForegroundWindow()
    $owner = Get-Process -Id ([MacDockValidationInput]::Owner($foreground)) -ErrorAction SilentlyContinue
    if ($owner.ProcessName -in 'consent','CredentialUIBroker','smartscreen','SecHealthUI','SecurityHealthSystray') {
        throw "Aviso de seguridad en primer plano: $($owner.ProcessName)"
    }
}

# IDs históricos investigados y aceptados por DetectionID exacto.
$script:KnownDefenderDetectionIds = @(
    '{8054F2C7-FCFB-4F6C-913B-4E25DB98644D}',
    '{1AB1877A-5BB1-4ED6-A8B4-E5EE7F8C51FA}',
    '{15228462-AEDA-4FD3-9068-784E88D6A9C4}',
    '{D35D7689-B40A-4573-A17D-CCF70BE64C87}',
    '{2C9AB703-23D8-4089-B40C-EB897FA6939B}',
    '{0E96EBA7-8520-4462-881C-F32448458594}',
    '{82C3C693-0084-4F85-BABD-E11DBE3F97AC}',
    '{65908C10-908A-40AE-ABDD-03AF37DB4B9D}',
    '{3D9867D7-3816-4161-AC5A-276E2D9CBDBA}',
    '{6CD31911-0361-4A03-A086-CE5C18C84DFE}',
    '{BD0EC4BF-4988-4F09-8FE7-C997704614A9}',
    '{EA30628D-E5B5-4314-BCDD-85803F30696F}',
    '{9C275541-D703-4AB4-A6D3-9B6FB000622D}',
    '{0D808DD2-0A78-47C0-BDD0-6AB610B3D13A}',
    # v32, 29/12/2026, ThreatID 2147814524. Cuarentenas completadas.
    # Véase docs/RUST-DEFENDER.md, «Detecciones de v32 y cuarentena».
    '{5D7D8B88-CBD3-4379-BA93-458CFA6689AD}', # Portable extraído.
    '{98638357-567C-4FD0-A1F1-76F4A4282581}', # dist-rust.
    '{98FBDB5D-4198-4BB9-A5F1-8DF3C249C85A}'  # Releases-rust.
)

function Get-UnknownDefenderDetections($Detections) {
    @($Detections | Where-Object {
        $id = [string]$_.DetectionID
        [string]::IsNullOrWhiteSpace($id) -or $script:KnownDefenderDetectionIds -notcontains $id
    })
}

$script:ValidationBinaryHashes = @{}

function Assert-ValidationDefender([datetime]$Since, [string[]]$Binaries) {
    $detections = @(Get-UnknownDefenderDetections @(Get-MpThreatDetection -ErrorAction Stop))
    if (!$detections.Count) { return }
    $names = @{}
    Get-MpThreat -ErrorAction Stop | ForEach-Object { $names[[string]$_.ThreatID] = $_.ThreatName }
    $report = foreach ($detection in $detections) {
        $files = @($detection.Resources | Where-Object { $_ -like 'file:_*' } |
            ForEach-Object { $_.Substring(6) } | Sort-Object -Unique)
        $fresh = $files.Count -eq 1 -and $Binaries -contains $files[0] -and
            $script:ValidationBinaryHashes.ContainsKey($files[0]) -and
            $detection.InitialDetectionTime -ge $Since
        [pscustomobject]@{
            Estado = if ($fresh) { 'DETECTADO' } else { 'ID desconocido: origen no acreditado' }
            DetectionID = $detection.DetectionID
            ThreatID = $detection.ThreatID
            ThreatName = $names[[string]$detection.ThreatID]
            FechaHora = $detection.InitialDetectionTime
            Resources = $detection.Resources
            SHA256Previo = if ($fresh) { $script:ValidationBinaryHashes[$files[0]] }
        }
    }
    $report = $report | Format-List | Out-String
    throw ("DEFENDER: parada obligatoria.`n" + $report.Trim())
}

function Test-ValidationBinary([string]$Path, [datetime]$Since, [string]$ExpectedHash = '') {
    Test-ValidationBinaries @($Path) $Since $ExpectedHash
}

function Test-ValidationBinaries([string[]]$Paths, [datetime]$Since, [string]$ExpectedHash = '') {
    $scanned = @(foreach ($path in $Paths) { Invoke-ValidationScan $path $Since $ExpectedHash })
    Start-Sleep -Seconds 20
    Assert-ValidationDefender $Since @($scanned | ForEach-Object { $_.Path })
    foreach ($binary in $scanned) {
        if ((Get-FileHash -LiteralPath $binary.Path -Algorithm SHA256).Hash -ne $binary.Hash) {
            throw "Cambió el SHA-256 durante el escaneo: $($binary.Path)"
        }
        $binary
    }
}

function Invoke-ValidationScan([string]$Path, [datetime]$Since, [string]$ExpectedHash) {
    $file = Get-Item -LiteralPath $Path -ErrorAction Stop
    $temp = [IO.Path]::GetFullPath((Join-Path $env:TEMP 'opencode')) + [IO.Path]::DirectorySeparatorChar
    if ($file.PSIsContainer -or $file.Extension -ne '.exe' -or
        !$file.FullName.StartsWith($temp, [StringComparison]::OrdinalIgnoreCase)) {
        throw "El ejecutable de pruebas debe estar bajo $temp"
    }
    for ($item = $file; $item; $item = $(if ($item -is [IO.FileInfo]) { $item.Directory } else { $item.Parent })) {
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw "Ruta de pruebas enlazada: $($item.FullName)" }
    }
    $exe = $file.FullName
    Assert-ValidationDefender $Since @($exe)
    $hash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash
    if ($ExpectedHash -and $hash -ne $ExpectedHash) { throw "SHA-256 inesperado: $exe" }
    if ($file.CreationTime -ge $Since -and $file.LastWriteTime -ge $Since) {
        $script:ValidationBinaryHashes[$exe] = $hash
        Write-Host "SHA-256 previo: $hash $exe"
    }
    $mp = Get-ChildItem "$env:ProgramData\Microsoft\Windows Defender\Platform" -Directory |
        Sort-Object LastWriteTime -Descending |
        ForEach-Object { Join-Path $_.FullName 'MpCmdRun.exe' } |
        Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } | Select-Object -First 1
    if (!$mp) { throw 'No se encuentra MpCmdRun.exe.' }
    Write-Host "Escaneo estático por ruta exacta: $exe"
    try {
        & $mp -Scan -ScanType 3 -File $exe | Out-Host
        $scanExit = $LASTEXITCODE
    } finally {
        Assert-ValidationDefender $Since @($exe)
    }
    if ($scanExit -ne 0) { throw "MpCmdRun devolvió $scanExit para $exe" }
    [pscustomobject]@{ Path = $exe; Hash = $hash }
}

function Assert-ValidationNoMacDock {
    if (Get-Process -Name '*MacDock*', 'Edrionyx' -ErrorAction SilentlyContinue) {
        throw 'Hay un proceso EDRIONYX o MacDock abierto. No se iniciará otro.'
    }
}

function New-MediaCheck([switch]$ListSessions) {
    Add-Type -AssemblyName System.Runtime.WindowsRuntime
    $managerType = [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager, Windows.Media.Control, ContentType=WindowsRuntime]
    $asTask = [System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
        $_.Name -eq 'AsTask' -and $_.IsGenericMethodDefinition -and
            $_.GetParameters().Length -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'
    } | Select-Object -First 1
    $operation = $managerType::RequestAsync()
    $task = $asTask.MakeGenericMethod($managerType).Invoke($null, @($operation))
    if (!$task.Wait(5000)) { throw 'NO VERIFICADA: GSMTC no respondió.' }
    $manager = $task.Result
    {
        foreach ($session in $manager.GetSessions()) {
            $status = $session.GetPlaybackInfo().PlaybackStatus.ToString()
            if ($ListSessions) {
                [pscustomobject]@{ Aplicacion = $session.SourceAppUserModelId; Estado = $status }
            } elseif ($status -eq 'Playing') {
                throw 'NO VERIFICADA: hay reproducción activa en GSMTC.'
            }
        }
    }.GetNewClosure()
}

function Assert-ValidationDataArguments([string[]]$Arguments) {
    if ($Arguments.Count -lt 2 -or $Arguments[0] -cne '--datos' -or
        ![IO.Path]::IsPathRooted($Arguments[1])) {
        throw 'Se requiere --datos seguido de una carpeta absoluta aislada.'
    }
    $root = [IO.Path]::GetFullPath((Join-Path $env:TEMP 'opencode')).TrimEnd('\') + '\'
    $data = Get-Item -LiteralPath $Arguments[1] -ErrorAction Stop
    if (!$data.PSIsContainer -or !$data.FullName.StartsWith($root, [StringComparison]::OrdinalIgnoreCase)) {
        throw 'La carpeta de --datos debe estar bajo %TEMP%\opencode.'
    }
    for ($item = $data; $item; $item = $item.Parent) {
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw "La carpeta de --datos pasa por un enlace: $($item.FullName)"
        }
    }
}

function Start-ValidationMacDock($Binary, [string[]]$Arguments, [datetime]$Since, [switch]$GuardarError) {
    Assert-ValidationDataArguments $Arguments
    Assert-ValidationNoMacDock
    if (!$Binary.Path -or !$Binary.Hash) { throw 'Se requiere un ejecutable escaneado con SHA-256.' }
    Assert-ValidationDefender $Since @($Binary.Path)
    if ((Get-FileHash -LiteralPath $Binary.Path -Algorithm SHA256).Hash -ne $Binary.Hash) {
        throw 'El ejecutable cambió después del escaneo.'
    }
    $argsForProcess = @('--datos', ('"' + $Arguments[1] + '"'))
    if ($Arguments.Count -gt 2) { $argsForProcess += $Arguments[2..($Arguments.Count-1)] }
    $options = @{}
    if ($GuardarError) { $options.RedirectStandardError = Join-Path $Arguments[1] 'arnes-stderr.txt' }
    $process = Start-Process -FilePath $Binary.Path -ArgumentList $argsForProcess -PassThru @options
    [void]$process.Handle
    $process
}

function Get-ValidationUnitExecutables([string[]]$CargoJson, [string]$Target) {
    $root = [IO.Path]::GetFullPath($Target).TrimEnd('\') + '\'
    foreach ($line in $CargoJson) {
        $message = ConvertFrom-Json -InputObject $line
        if ($message.reason -ne 'compiler-artifact' -or !$message.profile.test -or !$message.executable) {
            continue
        }
        $path = [IO.Path]::GetFullPath($message.executable)
        if (!$path.StartsWith($root, [StringComparison]::OrdinalIgnoreCase) -or
            [IO.Path]::GetFileName($path) -notmatch '^(Edrionyx|MacDock|macdock_[a-z_]+)-[a-f0-9]{16}\.exe$') {
            throw "Ejecutable de pruebas inesperado: $path"
        }
        $path
    }
}
