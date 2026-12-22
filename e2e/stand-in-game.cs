// Stands in for a game, and sends messages to other programs. It takes one command per line and answers with one line.
//
//   show       shows the window on the main monitor
//   move       moves it to the other monitor
//   hide, minimise, restore
//   front      brings it to the front, from behind any other window
//   keep       keeps other programs from coming to the front, until the user does something or the window closes
//   close      closes it. The next `show` opens a new one
//   cover      puts a window of the desktop's kind above it, as Win+D does with a game that can't be minimised
//   uncover
//   post <window class> <message> <wParam> <lParam>    <message> is a number or the name of a registered message
//   send <window class> <message> <wParam> <lParam>    waits for the answer, and says it
using System;
using System.Diagnostics;
using System.Drawing;
using System.Linq;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows.Forms;

static class StandInGame
{
    const string User = "user32.dll";
    const uint Lock = 1, Unlock = 2;
    [DllImport(User, CharSet = CharSet.Unicode)] static extern IntPtr FindWindow(string kind, string title);
    [DllImport(User, CharSet = CharSet.Unicode)] static extern uint RegisterWindowMessage(string name);
    [DllImport(User)] static extern bool PostMessage(IntPtr window, uint message, IntPtr wParam, IntPtr lParam);
    [DllImport(User)] static extern IntPtr SendMessage(IntPtr window, uint message, IntPtr wParam, IntPtr lParam);
    [DllImport(User)] static extern IntPtr GetForegroundWindow();
    [DllImport(User)] static extern bool SetForegroundWindow(IntPtr window);
    [DllImport(User)] static extern bool LockSetForegroundWindow(uint what);
    [DllImport(User)] static extern uint GetWindowThreadProcessId(IntPtr window, out int process);
    [DllImport(User)] static extern bool AttachThreadInput(uint thread, uint other, bool attach);
    [DllImport("kernel32.dll")] static extern uint GetCurrentThreadId();

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct Kind
    {
        public uint Style; public IntPtr Procedure; public int Extra, WindowExtra;
        public IntPtr Instance, Icon, Cursor, Background; public string Menu, Name;
    }
    [DllImport(User, CharSet = CharSet.Unicode)] static extern ushort RegisterClass(ref Kind kind);
    [DllImport(User, CharSet = CharSet.Unicode)] static extern IntPtr CreateWindowEx(uint extra, string kind, string title,
        uint style, int x, int y, int width, int height, IntPtr parent, IntPtr menu, IntPtr instance, IntPtr param);
    [DllImport(User)] static extern bool DestroyWindow(IntPtr window);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern IntPtr GetModuleHandle(string file);
    [DllImport("kernel32.dll", CharSet = CharSet.Ansi)] static extern IntPtr GetProcAddress(IntPtr file, string name);

    static readonly Size FromCorner = new Size(100, 100);
    static Form game;
    static IntPtr cover;

    static void Main()
    {
        // Windows Forms calls other threads' work on this one as soon as it has a window, even one that is not shown.
        var desk = new Control();
        desk.CreateControl();
        new Thread(() =>
        {
            for (string line; (line = Console.ReadLine()) != null; )
            {
                var words = line.Split(' ');
                bool isMessage = words[0] == "post" || words[0] == "send";
                Console.WriteLine(isMessage ? Tell(words) : desk.Invoke(new Func<string>(() => Play(words[0]))));
            }
            Environment.Exit(0);
        }) { IsBackground = true }.Start();
        Application.Run();
    }

    static string Play(string command)
    {
        if (command == "show")
        {
            game = game ?? new Form { Text = "Stand-in game", StartPosition = FormStartPosition.Manual };
            game.Location = Screen.PrimaryScreen.Bounds.Location + FromCorner;
            game.Show();
        }
        else if (command == "who") return ProgramInFront();
        else if (game == null) return "there is no window";
        else if (command == "move")
        {
            var other = Screen.AllScreens.FirstOrDefault(screen => !screen.Equals(Screen.FromControl(game)));
            if (other == null) return "there is no other monitor";
            game.Location = other.Bounds.Location + FromCorner;
        }
        else if (command == "hide") game.Hide();
        else if (command == "minimise") game.WindowState = FormWindowState.Minimized;
        else if (command == "restore") game.WindowState = FormWindowState.Normal;
        else if (command == "front") return ComeToFront(game.Handle);
        else if (command == "keep") return LockSetForegroundWindow(Lock) ? "ok" : "Windows refused it";
        else if (command == "close") { LockSetForegroundWindow(Unlock); game.Close(); game = null; }
        else if (command == "cover") Cover(game.Bounds);
        else if (command == "uncover") DestroyWindow(cover);
        else return "unknown command";
        return "ok";
    }

    // Windows gives the front only to a program that the user is using. The program in front shares that for a moment.
    static string ComeToFront(IntPtr window)
    {
        int process;
        uint own = GetCurrentThreadId(), front = GetWindowThreadProcessId(GetForegroundWindow(), out process);
        AttachThreadInput(own, front, true);
        bool done = SetForegroundWindow(window);
        AttachThreadInput(own, front, false);
        return done ? "ok" : "Windows refused it";
    }

    static string ProgramInFront()
    {
        int process;
        GetWindowThreadProcessId(GetForegroundWindow(), out process);
        return Process.GetProcessById(process).ProcessName;
    }

    static void Cover(Rectangle place)
    {
        const uint TopMost = 0x8, ToolWindow = 0x80, NoActivate = 0x8000000, Popup = 0x80000000, Visible = 0x10000000;
        var kind = new Kind { Name = "WorkerW", Procedure = GetProcAddress(GetModuleHandle(User), "DefWindowProcW") };
        RegisterClass(ref kind); // The second time it fails, because Windows knows this kind already.
        cover = CreateWindowEx(TopMost | ToolWindow | NoActivate, kind.Name, "", Popup | Visible, place.X, place.Y,
            place.Width, place.Height, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero);
    }

    static string Tell(string[] words)
    {
        IntPtr window = FindWindow(words[1], null);
        if (window == IntPtr.Zero) return "there is no such window";
        uint message;
        if (!uint.TryParse(words[2], out message)) message = RegisterWindowMessage(words[2]);
        IntPtr first = new IntPtr(long.Parse(words[3])), second = new IntPtr(long.Parse(words[4]));
        if (words[0] == "send") return SendMessage(window, message, first, second).ToString();
        return PostMessage(window, message, first, second) ? "ok" : "Windows refused it";
    }
}
