using System.Runtime.InteropServices;
using System.Security.Cryptography;

namespace Organizer;

internal sealed partial class PlatformKeys
{
    [StructLayout(LayoutKind.Sequential)]
    struct Blob { public int Length; public IntPtr Data; }

    [DllImport("crypt32.dll", SetLastError = true)]
    static extern bool CryptProtectData(ref Blob input, IntPtr description, IntPtr entropy,
        IntPtr reserved, IntPtr prompt, uint flags, out Blob output);
    [DllImport("crypt32.dll", SetLastError = true)]
    static extern bool CryptUnprotectData(ref Blob input, IntPtr description, IntPtr entropy,
        IntPtr reserved, IntPtr prompt, uint flags, out Blob output);
    [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr data);

    static byte[] Windows(byte[] bytes, bool save)
    {
        try { VerifyHello(); }
        catch (Exception)
        {
            throw new InvalidOperationException("Windows Hello ist nicht eingerichtet oder die Bestätigung wurde abgebrochen.");
        }
        var input = new Blob { Length = bytes.Length, Data = Marshal.AllocHGlobal(bytes.Length) };
        Blob output = default;
        try
        {
            Marshal.Copy(bytes, 0, input.Data, input.Length);
            // CRYPTPROTECT_UI_FORBIDDEN, scope = current user.
            bool ok = save
                ? CryptProtectData(ref input, 0, 0, 0, 0, 1, out output)
                : CryptUnprotectData(ref input, 0, 0, 0, 0, 1, out output);
            if (!ok) throw new CryptographicException("Windows-Geräteschlüssel nicht verfügbar.");
            var result = new byte[output.Length];
            Marshal.Copy(output.Data, result, 0, result.Length);
            return result;
        }
        finally
        {
            Marshal.Copy(new byte[input.Length], 0, input.Data, input.Length);
            Marshal.FreeHGlobal(input.Data);
            if (output.Data != 0)
            {
                Marshal.Copy(new byte[output.Length], 0, output.Data, output.Length);
                LocalFree(output.Data);
            }
        }
    }

    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint pid);
    [DllImport("combase.dll")] static extern int RoInitialize(uint mode);
    [DllImport("combase.dll")] static extern void RoUninitialize();
    [DllImport("combase.dll", CharSet = CharSet.Unicode, ExactSpelling = true)]
    static extern int WindowsCreateString(string text, int length, out IntPtr value);
    [DllImport("combase.dll")] static extern int WindowsDeleteString(IntPtr value);
    [DllImport("combase.dll")] static extern int RoGetActivationFactory(IntPtr name, ref Guid iid, out IntPtr result);

    delegate int RequestConsent(IntPtr self, IntPtr window, IntPtr message, ref Guid iid, out IntPtr operation);
    delegate int ReadInt(IntPtr self, out int value);
    delegate int CancelRequest(IntPtr self);
    static T Slot<T>(IntPtr self, int slot) where T : Delegate =>
        Marshal.GetDelegateForFunctionPointer<T>(Marshal.ReadIntPtr(Marshal.ReadIntPtr(self), slot * IntPtr.Size));

    // Win32 desktop interop, not the CoreWindow-only UWP API. The dialog
    // must be parented to this instance's foreground frontend window.
    static void VerifyHello()
    {
        var window = GetForegroundWindow();
        GetWindowThreadProcessId(window, out var owner);
        if (window == 0 || !uint.TryParse(Environment.GetEnvironmentVariable("ITOP_FRONTEND_PID"), out var pid) || pid != owner)
            throw new InvalidOperationException();
        const string name = "Windows.Security.Credentials.UI.UserConsentVerifier";
        const string text = "Identität für IT-Organizer Pro bestätigen";
        var interop = new Guid("39e050c3-4e74-441a-8dc0-b81104df949c");
        // IAsyncOperation<Windows.Security.Credentials.UI.UserConsentVerificationResult>
        var asyncResult = new Guid("fd596ffd-2318-558f-9dbe-d21df43764a5");
        var asyncInfo = new Guid("00000036-0000-0000-c000-000000000046");
        IntPtr factory = 0, message = 0, className = 0, operation = 0, info = 0;
        Marshal.ThrowExceptionForHR(RoInitialize(1));
        try
        {
            Marshal.ThrowExceptionForHR(WindowsCreateString(name, name.Length, out className));
            Marshal.ThrowExceptionForHR(WindowsCreateString(text, text.Length, out message));
            Marshal.ThrowExceptionForHR(RoGetActivationFactory(className, ref interop, out factory));
            Marshal.ThrowExceptionForHR(Slot<RequestConsent>(factory, 6)(factory, window, message, ref asyncResult, out operation));
            Marshal.ThrowExceptionForHR(Marshal.QueryInterface(operation, in asyncInfo, out info));
            var status = Slot<ReadInt>(info, 7);
            var until = Environment.TickCount64 + 90000;
            while (true)
            {
                Marshal.ThrowExceptionForHR(status(info, out var state));
                if (state == 1) break;
                if (state != 0) throw new OperationCanceledException();
                if (Environment.TickCount64 > until)
                {
                    Slot<CancelRequest>(info, 9)(info);
                    throw new TimeoutException();
                }
                Thread.Sleep(60);
            }
            Marshal.ThrowExceptionForHR(Slot<ReadInt>(operation, 8)(operation, out var result));
            if (result != 0) throw new OperationCanceledException();
        }
        finally
        {
            if (info != 0) Marshal.Release(info);
            if (operation != 0) Marshal.Release(operation);
            if (factory != 0) Marshal.Release(factory);
            WindowsDeleteString(message);
            WindowsDeleteString(className);
            RoUninitialize();
        }
    }
}
