// Stands in for toneflip-window.exe, so that a test can play the window without one on the screen. Every order of the
// tray program goes to the test, and every command of the test goes to the tray program. Like the real program, it ends
// when its input ends, after so many milliseconds as STAND_IN_END says. It also ends when the test hangs up.
using System;
using System.IO;
using System.IO.Pipes;
using System.Threading;

static class StandInWindow
{
    static void Main()
    {
        string name = Path.GetFileName(Environment.GetEnvironmentVariable("TONEFLIP_FAKE"));
        var test = new NamedPipeClientStream(".", name, PipeDirection.InOut, PipeOptions.Asynchronous);
        test.Connect(5000);
        new Thread(() =>
        {
            Copy(Console.OpenStandardInput(), test);
            Thread.Sleep(Convert.ToInt32(Environment.GetEnvironmentVariable("STAND_IN_END")));
            Environment.Exit(0);
        }) { IsBackground = true }.Start();
        Copy(test, Console.OpenStandardOutput());
    }

    static void Copy(Stream from, Stream to)
    {
        try { from.CopyTo(to); }
        catch (IOException) { } // The other side has ended.
    }
}
