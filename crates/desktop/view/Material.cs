using System;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Documents;
using System.Windows.Input;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Threading;
using D = System.Collections.Generic.Dictionary<string,object>;

namespace RustDeck {
public partial class View {
    // The top-level HWND retains its native caption, maximize and resize behavior.
    // A lower DirectComposition target sits ABOVE an HWND's own Present surface
    // but below its child windows. Only HyperGlass needs a child surface.
    static class MaterialNative {
        [StructLayout(LayoutKind.Sequential)] internal struct Margins { public int Left, Right, Top, Bottom; }
        [StructLayout(LayoutKind.Sequential)] internal struct Rect { public int Left, Top, Right, Bottom; }
        [DllImport("dwmapi.dll")] internal static extern int DwmSetWindowAttribute(IntPtr hwnd, int attribute, ref int value, int size);
        [DllImport("dwmapi.dll")] internal static extern int DwmExtendFrameIntoClientArea(IntPtr hwnd, ref Margins margins);
        [DllImport("dwmapi.dll")] internal static extern int DwmIsCompositionEnabled(out bool enabled);
        [DllImport("user32.dll")] internal static extern bool GetClientRect(IntPtr hwnd, out Rect rect);
        [DllImport("user32.dll")] internal static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int width, int height, int flags);
        [DllImport("user32.dll")] internal static extern bool IsIconic(IntPtr hwnd);
    }

    bool glassRunning, systemBackdrop;
    bool materialClosed, materialQueued, materialDark, materialAttached;
    string requestedMaterial, activeMaterial, failedGlass;
    D requestedLook;
    float[] optics;
    HwndSource outerSource, glassHost;
    AdornerDecorator glassSurface;
    DispatcherTimer glassStartup;
    int startupTicks;

    static bool EffectsAvailable() {
        bool composed;
        if (SystemParameters.HighContrast || SystemParameters.IsRemoteSession ||
            SystemParameters.IsRemotelyControlled || MaterialNative.DwmIsCompositionEnabled(out composed) < 0 ||
            !composed || RenderCapability.Tier == 0) return false;
        // WinRT exposes the user's transparency preference. Fail closed if its
        // projection isn't available on this version of the desktop CLR.
        try {
            var type = Type.GetType("Windows.UI.ViewManagement.UISettings, Windows, ContentType=WindowsRuntime");
            return type != null && (bool)type.GetProperty("AdvancedEffectsEnabled").GetValue(Activator.CreateInstance(type));
        } catch (Exception) { return false; }
    }

    bool Backdrop(int value) {
        const int SystemBackdropType = 38;
        var margins = new MaterialNative.Margins { Left = value > 1 ? -1 : 0 };
        int hr = MaterialNative.DwmSetWindowAttribute(hwnd, SystemBackdropType, ref value, 4);
        return MaterialNative.DwmExtendFrameIntoClientArea(hwnd, ref margins) >= 0 && hr >= 0;
    }

    void Frame(string mode) {
        int kind = mode == "acrylic" ? 3 : mode == "mica_alt" ? 4 : mode == "mica" ? 2 : 1;
        systemBackdrop = kind > 1 && Backdrop(kind);
        if (!systemBackdrop) Backdrop(1);
        var target = outerSource.CompositionTarget;
        var fallback = C("frame") as SolidColorBrush;
        var color = fallback == null ? SystemColors.WindowColor : fallback.Color;
        color.A = 255;
        target.BackgroundColor = systemBackdrop ? Colors.Transparent : color;
        Background = systemBackdrop ? Brushes.Transparent : new SolidColorBrush(color);
    }

    void SetMaterial(string material, bool dark, D look) {
        if (materialClosed || hwnd == IntPtr.Zero || root == null) return;
        if (outerSource == null) {
            outerSource = HwndSource.FromHwnd(hwnd);
            if (outerSource == null) return;
            outerSource.AddHook(MaterialHook);
        }
        requestedLook = look;
        requestedMaterial = material;
        materialDark = dark;
        int caption = dark && !SystemParameters.HighContrast ? 1 : 0;
        MaterialNative.DwmSetWindowAttribute(hwnd, 20, ref caption, 4);
        string mode = material == "auto" ? "mica" : material;
        if (mode == null || mode == "solid" || !EffectsAvailable()) mode = "solid";
        if (mode != "glass") {
            failedGlass = null;
            DetachGlass();
            activeMaterial = mode;
            Frame(mode);
            UpdateWashes(false);
            return;
        }
        var values = Obj(look,"glass") ?? look;
        optics = new float[] { I(values,"frost",52), I(values,"tint",50),
                               I(values,"refraction",67), I(values,"saturation",62) };
        string signature = string.Join(",", optics) + dark;
        if (failedGlass == signature) {
            Frame("solid");
            UpdateWashes(false);
            return;
        }
        failedGlass = null;
        if (glassHost == null) {
            Frame("solid");
            UpdateWashes(false);
            try { StartGlassHost(); }
            catch (Exception) { FailGlass(); return; }
        }
        activeMaterial = "glass";
        UpdateWashes(glassRunning);
        RefreshGlass();
    }

    void RefreshGlass() {
        if (materialClosed || activeMaterial != "glass" || glassHost == null) return;
        if (!IsVisible || WindowState == WindowState.Minimized || MaterialNative.IsIconic(hwnd)) {
            SuspendGlass();
            return;
        }
        try {
            bool first = !materialAttached;
            materialAttached = true;
            var state = Call(new { a = "glass", hwnd = hwnd.ToInt64(), dark = materialDark, @params = optics });
            if (B(state,"running")) {
                CancelGlassStartup();
                if (!glassRunning) { glassRunning = true; UpdateWashes(true); }
            } else if (first || B(state,"starting")) {
                if (glassRunning) { glassRunning = false; UpdateWashes(false); }
                if (glassStartup == null) {
                    startupTicks = 0;
                    glassStartup = new DispatcherTimer(DispatcherPriority.Background, Dispatcher);
                    glassStartup.Interval = TimeSpan.FromMilliseconds(65);
                    glassStartup.Tick += OnGlassStartup;
                }
                glassStartup.Start();
            } else FailGlass();
        } catch (Exception) { FailGlass(); }
    }

    void OnGlassStartup(object sender, EventArgs e) {
        if (!IsVisible || MaterialNative.IsIconic(hwnd)) {
            SuspendGlass();
            return;
        }
        if (++startupTicks >= 50) FailGlass();
        else RefreshGlass();
    }
    void CancelGlassStartup() {
        if (glassStartup == null) return;
        glassStartup.Stop();
        glassStartup.Tick -= OnGlassStartup;
        glassStartup = null;
    }
    void FailGlass() {
        failedGlass = string.Join(",", optics) + materialDark;
        activeMaterial = "solid";
        DetachGlass();
        Frame("solid");
        UpdateWashes(false);
    }

    IntPtr MaterialHook(IntPtr handle, int message, IntPtr wp, IntPtr lp, ref bool handled) {
        if (materialClosed) return IntPtr.Zero;
        if (message == 0x0005 && glassHost != null) SizeGlassHost(); // WM_SIZE
        bool policy = message == 0x031E || message == 0x001A || message == 0x031A;
        bool check = glassHost != null && (message == 0x02E0 || message == 0x0006 ||
            message == 0x0018 || message == 0x0232 || (message == 0x0005 && !glassRunning));
        if ((policy || check) && !materialQueued) {
            materialQueued = true;
            Dispatcher.BeginInvoke(DispatcherPriority.Loaded, new Action(delegate {
                materialQueued = false;
                if (materialClosed) return;
                SizeGlassHost();
                SetMaterial(requestedMaterial, materialDark, requestedLook);
            }));
        }
        return IntPtr.Zero;
    }

    void StartGlassHost() {
        MaterialNative.Rect rect;
        if (!MaterialNative.GetClientRect(hwnd, out rect)) throw new InvalidOperationException();
        var p = new HwndSourceParameters("RustDeck Systems", Math.Max(1, rect.Right), Math.Max(1, rect.Bottom)) {
            ParentWindow = hwnd,
            WindowStyle = 0x50000000, // WS_CHILD | WS_VISIBLE
            UsesPerPixelTransparency = true,
            TreatAsInputRoot = true
        };
        glassHost = new HwndSource(p);
        glassHost.SizeToContent = SizeToContent.Manual;
        // Retain hit testing on clear parts of the frame at minimum opacity.
        glassHost.CompositionTarget.BackgroundColor = Color.FromArgb(1,0,0,0);
        IInputElement old = root.IsKeyboardFocusWithin ? Keyboard.FocusedElement : null;
        if (!ReferenceEquals(Content, root)) throw new InvalidOperationException();
        Content = null;
        UpdateLayout();
        glassSurface = new AdornerDecorator();
        glassSurface.Resources.MergedDictionaries.Add(Resources);
        glassSurface.DataContext = DataContext;
        glassSurface.FlowDirection = FlowDirection;
        TextElement.SetFontFamily(glassSurface, FontFamily);
        TextElement.SetFontSize(glassSurface, FontSize);
        TextElement.SetForeground(glassSurface, Foreground);
        glassSurface.Child = root;
        glassHost.RootVisual = glassSurface;
        SizeGlassHost();
        RestoreGlassFocus(old);
    }

    void RestoreGlassFocus(IInputElement element) {
        if (element == null) return;
        Dispatcher.BeginInvoke(DispatcherPriority.Input, new Action(delegate {
            if (IsActive && !materialClosed && !root.IsKeyboardFocusWithin) Keyboard.Focus(element);
        }));
    }
    void SizeGlassHost() {
        if (glassHost == null || glassHost.IsDisposed) return;
        MaterialNative.Rect r;
        if (MaterialNative.GetClientRect(hwnd, out r) && r.Right > 0 && r.Bottom > 0) {
            // Device pixels already reflect current monitor DPI. WPF sizes its
            // child tree in DIPs using the child HWND's own per-monitor scale.
            MaterialNative.SetWindowPos(glassHost.Handle, IntPtr.Zero, 0, 0, r.Right, r.Bottom, 0x14);
        }
    }

    void SyncGlassVisibility() {
        if (materialClosed || activeMaterial != "glass" || glassHost == null) return;
        if (!IsVisible || WindowState == WindowState.Minimized) SuspendGlass();
        else if (!materialAttached) RefreshGlass();
    }

    // Keep the child HWND in place to preserve the user's focus and edits.
    // A hidden window needs neither a live capture session nor a startup poll.
    void SuspendGlass() {
        CancelGlassStartup();
        if (materialAttached) {
            materialAttached = false;
            try { Call(new { a = "glass", hwnd = hwnd.ToInt64(), dark = materialDark, @params = (float[])null }); }
            catch (Exception) { /* Always release the child HWND even if shutdown has begun. */ }
        }
        if (glassRunning) {
            glassRunning = false;
            if (!materialClosed) UpdateWashes(false);
        }
    }

    void DetachGlass() {
        SuspendGlass();
        if (glassHost == null) return;
        IInputElement old = root.IsKeyboardFocusWithin ? Keyboard.FocusedElement : null;
        var host = glassHost;
        glassHost = null;
        if (!host.IsDisposed) host.RootVisual = null;
        if (glassSurface != null) {
            glassSurface.Child = null;
            glassSurface.Resources.MergedDictionaries.Clear();
            glassSurface = null;
        }
        if (!host.IsDisposed) host.Dispose();
        if (!materialClosed && Content == null) {
            Content = root;
            UpdateLayout();
            RestoreGlassFocus(old);
        }
    }
    void StopMaterial() {
        materialClosed = true;
        if (outerSource != null && !outerSource.IsDisposed) outerSource.RemoveHook(MaterialHook);
        DetachGlass();
        outerSource = null;
    }
}
}
