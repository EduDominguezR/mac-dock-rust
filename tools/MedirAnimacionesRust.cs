using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Imaging;
using System.Globalization;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Windows.Forms;

public static class MedirAnimacionesRust
{
    [StructLayout(LayoutKind.Sequential)]
    struct Rect { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)]
    struct PointI { public int X, Y; }

    [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
    [DllImport("kernel32.dll", EntryPoint = "SetThreadExecutionState")]
    public static extern uint ExecutionState(uint flags);
    public static bool KeepAwake(uint flags) { return ExecutionState(flags) != 0; }
    [DllImport("user32.dll")] static extern IntPtr GetDC(IntPtr hwnd);
    [DllImport("user32.dll")] static extern int ReleaseDC(IntPtr hwnd, IntPtr dc);
    [DllImport("gdi32.dll")] static extern bool BitBlt(IntPtr dest, int x, int y, int w, int h,
        IntPtr src, int sx, int sy, uint rop);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr hwnd, out Rect rect);
    [DllImport("user32.dll")] static extern IntPtr GetTopWindow(IntPtr hwnd);
    [DllImport("user32.dll")] static extern IntPtr GetWindow(IntPtr hwnd, uint direction);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr hwnd, StringBuilder name, int count);
    [DllImport("user32.dll", EntryPoint = "GetWindowLongPtrW")] static extern IntPtr GetWindowLongPtr(IntPtr hwnd, int index);
    [DllImport("user32.dll")] static extern bool GetLayeredWindowAttributes(IntPtr hwnd, out uint key, out byte alpha, out uint flags);
    [DllImport("user32.dll")] static extern bool IsWindow(IntPtr hwnd);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] static extern bool IsIconic(IntPtr hwnd);
    [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr hwnd, int command);
    [DllImport("user32.dll")] static extern bool PostMessage(IntPtr hwnd, uint message, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(PointI point);
    [DllImport("user32.dll")] static extern bool ScreenToClient(IntPtr hwnd, ref PointI point);

    static Rectangle Bounds(IntPtr hwnd)
    {
        Rect r;
        if (!GetWindowRect(hwnd, out r)) return Rectangle.Empty;
        return Rectangle.FromLTRB(r.Left, r.Top, r.Right, r.Bottom);
    }

    sealed class Fixture : Form
    {
        public Fixture(Rectangle bounds)
        {
            Text = "MacDock v33 - ventana de prueba propia";
            StartPosition = FormStartPosition.Manual;
            AutoScaleMode = AutoScaleMode.None;
            Bounds = bounds;
            TopMost = true;
            DoubleBuffered = true;
        }
        protected override void OnPaint(PaintEventArgs e)
        {
            e.Graphics.Clear(Color.FromArgb(249, 18, 211));
            using (var marker = new SolidBrush(Color.FromArgb(24, 237, 125)))
                e.Graphics.FillRectangle(marker, ClientSize.Width / 4, ClientSize.Height / 4,
                    ClientSize.Width / 2, ClientSize.Height / 2);
        }
    }

    static Rectangle FixtureBounds()
    {
        Rectangle work = Screen.PrimaryScreen.WorkingArea;
        return new Rectangle(work.Left + (work.Width - 380) / 2, work.Top + work.Height / 3, 380, 240);
    }

    public static void RunFixture(string output)
    {
        using (var form = new Fixture(FixtureBounds()))
        using (var timer = new System.Windows.Forms.Timer { Interval = 20000 })
        {
            string show = Path.Combine(output, "mostrar-propia.txt");
            File.WriteAllText(Path.Combine(output, "fixture-lista.txt"), Process.GetCurrentProcess().Id.ToString(CultureInfo.InvariantCulture));
            var wait = Stopwatch.StartNew();
            while (!File.Exists(show) && wait.Elapsed.TotalSeconds < 12) Thread.Sleep(20);
            if (!File.Exists(show)) return;
            form.Shown += (s, e) => File.WriteAllText(Path.Combine(output, "ventana-propia.txt"),
                Process.GetCurrentProcess().Id + "," + form.Handle.ToInt64());
            timer.Tick += (s, e) => form.Close();
            timer.Start();
            Application.Run(form);
        }
    }

    public static void WriteIcon(string path)
    {
        const int size = 32;
        const int bytes = 40 + size * size * 4 + size * 4;
        using (var writer = new BinaryWriter(File.Create(path)))
        {
            writer.Write((ushort)0); writer.Write((ushort)1); writer.Write((ushort)1);
            writer.Write((byte)size); writer.Write((byte)size);
            writer.Write((ushort)0); writer.Write((ushort)1); writer.Write((ushort)32);
            writer.Write(bytes); writer.Write(22);
            writer.Write(40); writer.Write(size); writer.Write(size * 2);
            writer.Write((ushort)1); writer.Write((ushort)32);
            for (int i = 0; i < 6; i++) writer.Write(0);
            for (int i = 0; i < size * size; i++) writer.Write(0xffe8fe12u);
            writer.Write(new byte[size * 4]);
        }
    }

    static bool OwnedDockClick(int pid, IntPtr dock)
    {
        var area = Bounds(dock);
        if (area.Width <= 0 || area.Height <= 0) return false;
        int left = area.Width, right = -1, top = area.Height, bottom = -1, count = 0;
        using (var bitmap = new Bitmap(area.Width, area.Height))
        using (var graphics = Graphics.FromImage(bitmap))
        {
            graphics.CopyFromScreen(area.Location, Point.Empty, area.Size, CopyPixelOperation.SourceCopy);
            for (int y = 0; y < area.Height; y++)
                for (int x = 0; x < area.Width; x++)
                {
                    Color pixel = bitmap.GetPixel(x, y);
                    if (pixel.R < 210 || pixel.G < 240 || pixel.B > 40) continue;
                    left = Math.Min(left, x); right = Math.Max(right, x);
                    top = Math.Min(top, y); bottom = Math.Max(bottom, y);
                    count++;
                }
        }
        int w = right - left + 1, h = bottom - top + 1;
        if (w < 12 || h < 12 || w > 120 || h > 120 || count < w * h * 0.7) return false;
        var center = new PointI { X = area.X + (left + right) / 2, Y = area.Y + (top + bottom) / 2 };
        uint owner;
        if (WindowFromPoint(center) != dock || GetWindowThreadProcessId(dock, out owner) == 0 ||
            owner != pid || !ScreenToClient(dock, ref center)) return false;
        var lParam = new IntPtr((center.X & 0xffff) | (center.Y << 16));
        return PostMessage(dock, 0x201, new IntPtr(1), lParam) && PostMessage(dock, 0x202, IntPtr.Zero, lParam);
    }

    static bool ForeignPowerShellWindow()
    {
        for (IntPtr hwnd = GetTopWindow(IntPtr.Zero); hwnd != IntPtr.Zero; hwnd = GetWindow(hwnd, 2))
        {
            if (!IsWindowVisible(hwnd)) continue;
            uint pid;
            if (GetWindowThreadProcessId(hwnd, out pid) == 0) continue;
            try
            {
                using (var process = Process.GetProcessById((int)pid))
                    if (String.Equals(process.ProcessName, "powershell", StringComparison.OrdinalIgnoreCase))
                        return true;
            }
            catch (ArgumentException) { }
        }
        return false;
    }

    static int Overlays(int pid, IntPtr dock, IntPtr fixture, int sample, StreamWriter log)
    {
        int z = 0, dockZ = -1, fixtureZ = -1, count = 0;
        var found = new List<string>();
        for (IntPtr hwnd = GetTopWindow(IntPtr.Zero); hwnd != IntPtr.Zero && z < 4096; hwnd = GetWindow(hwnd, 2), z++)
        {
            if (hwnd == dock) dockZ = z;
            if (hwnd == fixture) fixtureZ = z;
            uint owner;
            GetWindowThreadProcessId(hwnd, out owner);
            if (owner != pid) continue;
            var cls = new StringBuilder(96);
            GetClassName(hwnd, cls, cls.Capacity);
            if (!cls.ToString().StartsWith("MacDockAnimOverlay_", StringComparison.Ordinal)) continue;
            count++;
            uint key, flags;
            byte alpha;
            string actualAlpha = GetLayeredWindowAttributes(hwnd, out key, out alpha, out flags)
                ? alpha.ToString(CultureInfo.InvariantCulture) : "NO VERIFICADA";
            var bounds = Bounds(hwnd);
            found.Add(String.Join(",", hwnd.ToInt64(), cls, z, IsWindowVisible(hwnd),
                GetWindowLongPtr(hwnd, -20).ToInt64().ToString("X"), actualAlpha,
                bounds.X, bounds.Y, bounds.Width, bounds.Height));
        }
        foreach (string row in found) log.WriteLine("{0},{1},{2},{3}", sample, dockZ, fixtureZ, row);
        return count;
    }

    static ulong MarkerBitmap(Bitmap bitmap, int[] pixels, Rectangle roi, out Rectangle box)
    {
        var local = new Rectangle(0, 0, roi.Width, roi.Height);
        var data = bitmap.LockBits(local, ImageLockMode.ReadOnly, PixelFormat.Format32bppRgb);
        try { Marshal.Copy(data.Scan0, pixels, 0, pixels.Length); }
        finally { bitmap.UnlockBits(data); }
        int left = roi.Width, top = roi.Height, right = -1, bottom = -1;
        ulong hash = 14695981039346656037UL;
        for (int y = 0; y < roi.Height; y++)
            for (int x = 0; x < roi.Width; x++)
            {
                int i = y * roi.Width + x;
                int c = pixels[i] & 0xffffff;
                int r = c >> 16, g = (c >> 8) & 255, b = c & 255;
                if (!(r > 225 && g < 55 && b > 170 && b < 240) &&
                    !(r < 55 && g > 210 && b > 90 && b < 155))
                {
                    pixels[i] = 0;
                    continue;
                }
                hash = unchecked((hash ^ (uint)i ^ ((uint)c << 1)) * 1099511628211UL);
                left = Math.Min(left, x); right = Math.Max(right, x);
                top = Math.Min(top, y); bottom = Math.Max(bottom, y);
            }
        box = right < 0 ? Rectangle.Empty : Rectangle.FromLTRB(
            roi.X + left, roi.Y + top, roi.X + right + 1, roi.Y + bottom + 1);
        return hash;
    }

    static void Capture(int pid, IntPtr dock, IntPtr fixture, Rectangle roi, string output,
        string name, int round, Action trigger, Action guard, Func<bool> correctEnd)
    {
        var stem = Path.Combine(output, name + "-" + round);
        using (var bitmap = new Bitmap(roi.Width, roi.Height, PixelFormat.Format32bppRgb))
        using (var strip = new Bitmap(1440, 180, PixelFormat.Format32bppRgb))
        using (var panel = new Bitmap(roi.Width, roi.Height, PixelFormat.Format32bppRgb))
        using (var draw = Graphics.FromImage(strip))
        using (var g = Graphics.FromImage(bitmap))
        using (var trace = new StreamWriter(stem + ".csv"))
        using (var overlay = new StreamWriter(stem + "-overlay.csv"))
        {
            trace.WriteLine("Muestra,Ms,X,Y,Ancho,Alto,Hash,Overlays");
            overlay.WriteLine("Muestra,ZDock,ZFixture,HWND,Clase,Z,Visible,EstiloEx,Alfa,X,Y,Ancho,Alto");
            var pixels = new int[roi.Width * roi.Height];
            var distinct = new HashSet<ulong>();
            int overlays = 0, tile = 0, missed = 0, next = 0;
            double firstOverlay = -1;
            var dc = GetDC(IntPtr.Zero);
            if (dc == IntPtr.Zero) throw new InvalidOperationException("DC de pantalla no disponible");
            var clock = Stopwatch.StartNew();
            double actionAt = 240;
            bool sent = false;
            try
            {
                for (int sample = 0; next < 1500; sample++, next += 12)
                {
                    while (clock.Elapsed.TotalMilliseconds < next)
                    {
                        Application.DoEvents();
                        Thread.Yield();
                    }
                    if (clock.Elapsed.TotalMilliseconds >= next + 12) { missed++; continue; }
                    if (sample % 16 == 0) guard();
                    if (!sent && next >= 240)
                    {
                        actionAt = clock.Elapsed.TotalMilliseconds;
                        trigger();
                        sent = true;
                    }
                    double at = clock.Elapsed.TotalMilliseconds - actionAt;
                    IntPtr dest = g.GetHdc();
                    try
                    {
                        if (!BitBlt(dest, 0, 0, roi.Width, roi.Height, dc, roi.X, roi.Y, 0x40cc0020))
                            throw new InvalidOperationException("BitBlt CAPTUREBLT falló");
                    }
                    finally { g.ReleaseHdc(dest); }
                    Rectangle box;
                    ulong hash = MarkerBitmap(bitmap, pixels, roi, out box);
                    int seen = Overlays(pid, dock, fixture, sample, overlay);
                    overlays = Math.Max(overlays, seen);
                    if (seen > 0 && sent && firstOverlay < 0) firstOverlay = at;
                    if (sent && at <= 600) distinct.Add(hash);
                    trace.WriteLine(String.Format(CultureInfo.InvariantCulture, "{0},{1:F3},{2},{3},{4},{5},{6:X16},{7}",
                        sample, at, box.X, box.Y, box.Width, box.Height, hash, seen));
                    if (tile < 8 && (tile == 0 || sent && at >= (tile - 1) * 65))
                    {
                        var bits = panel.LockBits(new Rectangle(0, 0, roi.Width, roi.Height),
                            ImageLockMode.WriteOnly, PixelFormat.Format32bppRgb);
                        try { Marshal.Copy(pixels, 0, bits.Scan0, pixels.Length); }
                        finally { panel.UnlockBits(bits); }
                        draw.DrawImage(panel, tile * 180, 0, 180, 180);
                        tile++;
                    }
                }
            }
            finally { ReleaseDC(IntPtr.Zero, dc); }
            guard();
            int ghosts = Overlays(pid, dock, fixture, -1, overlay);
            bool end = sent && correctEnd();
            strip.Save(stem + ".png", ImageFormat.Png);
            string summary = Path.Combine(output, "resumen.csv");
            if (!File.Exists(summary))
                File.WriteAllText(summary, "Accion,Ronda,Muestras,Omitidas,Distintos600ms,OverlaysMax,PrimerOverlayMs,Fantasmas,FinCorrecto\n");
            File.AppendAllText(summary, String.Format(CultureInfo.InvariantCulture,
                "{0},{1},{2},{3},{4},{5},{6:F3},{7},{8}\n",
                name, round, 125 - missed, missed, distinct.Count, overlays, firstOverlay, ghosts, end));
            if (!end || ghosts != 0) throw new InvalidOperationException("Estado final incorrecto: " + name);
        }
    }

    public static void Run(int dockPid, IntPtr dock, string output, int round, Action guard)
    {
        Rectangle screen = Screen.PrimaryScreen.Bounds;
        Rectangle dockRect = Bounds(dock);
        if (dockRect.IsEmpty) throw new InvalidOperationException("Falta el rectángulo del Dock");
        var bounds = FixtureBounds();
        var roi = Rectangle.Intersect(screen, Rectangle.Union(bounds, dockRect));
        if (roi.Width <= 0 || roi.Height <= 0) throw new InvalidOperationException("Región vacía");
        using (var form = new Fixture(bounds))
        {
            var hwnd = form.Handle;
            form.Show();
            form.Update();
            Application.DoEvents();
            form.Hide();
            Capture(dockPid, dock, hwnd, roi, output, "mostrar-ventana", round,
                () => { form.Show(); form.Update(); }, guard,
                () => IsWindowVisible(hwnd) && !IsIconic(hwnd));
            if (MarkerVisibilityMissing(output, round))
                throw new InvalidOperationException("No se detectaron los marcadores de la ventana propia");
            Capture(dockPid, dock, hwnd, roi, output, "minimizar", round,
                () => ShowWindow(hwnd, 6), guard, () => IsIconic(hwnd));
            Capture(dockPid, dock, hwnd, roi, output, "restaurar-sistema", round,
                () => ShowWindow(hwnd, 9), guard, () => IsWindowVisible(hwnd) && !IsIconic(hwnd));
            Capture(dockPid, dock, hwnd, roi, output, "cerrar", round,
                form.Close, guard, () => !IsWindow(hwnd));
        }
        guard();
        if (ForeignPowerShellWindow())
        {
            File.WriteAllText(Path.Combine(output, "lanzamiento-" + round + ".txt"),
                "NO VERIFICADA: hay otra ventana de PowerShell visible.");
            return;
        }
        string started = Path.Combine(output, "ventana-propia.txt");
        string ready = Path.Combine(output, "fixture-lista.txt");
        string show = Path.Combine(output, "mostrar-propia.txt");
        foreach (string path in new[] { started, ready, show })
            if (File.Exists(path)) File.Delete(path);
        if (!OwnedDockClick(dockPid, dock))
            throw new InvalidOperationException("No se acreditó el icono propio");
        var startup = Stopwatch.StartNew();
        while (!File.Exists(ready) && startup.Elapsed.TotalSeconds < 8)
        {
            guard();
            Thread.Sleep(50);
        }
        if (!File.Exists(ready))
            throw new InvalidOperationException("El lanzamiento por el Dock no confirmó el fixture");
        File.WriteAllText(Path.Combine(output, "lanzamiento-" + round + ".txt"),
            String.Format(CultureInfo.InvariantCulture, "Preparación desde clic: {0:F1} ms", startup.Elapsed.TotalMilliseconds));
        Capture(dockPid, dock, IntPtr.Zero, roi, output, "lanzar-dock", round,
            () => File.WriteAllText(show, "mostrar"),
            guard, () => CloseLaunchedFixture(started));
    }

    static bool CloseLaunchedFixture(string startFile)
    {
        if (!File.Exists(startFile)) return false;
        string[] identity = File.ReadAllText(startFile).Split(',');
        uint expected, live;
        long raw;
        if (identity.Length != 2 || !UInt32.TryParse(identity[0], out expected) ||
            !Int64.TryParse(identity[1], out raw)) return false;
        var hwnd = new IntPtr(raw);
        return GetWindowThreadProcessId(hwnd, out live) != 0 && live == expected &&
            IsWindowVisible(hwnd) && PostMessage(hwnd, 0x10, IntPtr.Zero, IntPtr.Zero);
    }

    static bool MarkerVisibilityMissing(string output, int round)
    {
        foreach (string line in File.ReadLines(Path.Combine(output, "mostrar-ventana-" + round + ".csv")))
        {
            string[] fields = line.Split(',');
            int w;
            if (fields.Length == 8 && Int32.TryParse(fields[4], out w) && w >= 200) return false;
        }
        return true;
    }
}
