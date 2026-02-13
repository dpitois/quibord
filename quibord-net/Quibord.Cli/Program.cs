using Quibord.Core.Models;
using Quibord.Data;
using Quibord.Cli.Screens;
using Spectre.Console;

namespace Quibord.Cli;

enum AppState
{
    Dashboard,
    Help,
    About,
    Quit
}

class Program
{
    private const string AlternateBufferEnter = "\u001b[?1049h";
    private const string AlternateBufferExit = "\u001b[?1049l";

    static void Main(string[] args)
    {
        bool isCheckMode = args.Contains("--check");
        var theme = Themes.Dracula;
        var lessonManager = new LessonManager();
        string lessonsPath = FindLessonsPath();
        
        if (!string.IsNullOrEmpty(lessonsPath))
            lessonManager.LoadFromDirectory(lessonsPath);

        if (isCheckMode)
        {
            AnsiConsole.Write(DashboardScreen.Create(theme));
            return;
        }

        // Use direct Console.Write for terminal control sequences
        Console.Write(AlternateBufferEnter);
        AnsiConsole.Cursor.Hide();

        try
        {
            var state = AppState.Dashboard;
            while (state != AppState.Quit)
            {
                AnsiConsole.Clear();

                switch (state)
                {
                    case AppState.Dashboard:
                        AnsiConsole.Write(DashboardScreen.Create(theme));
                        break;
                    case AppState.Help:
                        AnsiConsole.Write(new Align(HelpScreen.Create(theme), HorizontalAlignment.Center, VerticalAlignment.Middle));
                        break;
                    case AppState.About:
                        AnsiConsole.Write(new Align(AboutScreen.Create(theme), HorizontalAlignment.Center, VerticalAlignment.Middle));
                        break;
                }

                var key = Console.ReadKey(true);
                state = HandleInput(key, state);
            }
        }
        finally
        {
            AnsiConsole.Cursor.Show();
            Console.Write(AlternateBufferExit);
            Console.Out.Flush();
        }
    }

    static AppState HandleInput(ConsoleKeyInfo key, AppState currentState)
    {
        char c = key.KeyChar;
        return currentState switch
        {
            AppState.Dashboard => c switch
            {
                'q' => AppState.Quit,
                'a' => AppState.About,
                '?' => AppState.Help,
                _ => AppState.Dashboard
            },
            AppState.Help or AppState.About => (key.Key == ConsoleKey.Escape || c == 'a' || c == '?') 
                ? AppState.Dashboard 
                : currentState,
            _ => currentState
        };
    }

    static string FindLessonsPath()
    {
        var currentDir = new DirectoryInfo(Directory.GetCurrentDirectory());
        while (currentDir != null)
        {
            var potentialPath = Path.Combine(currentDir.FullName, "quibord-rs", "data", "lessons");
            if (Directory.Exists(potentialPath)) return potentialPath;
            currentDir = currentDir.Parent;
        }
        return "";
    }
}
