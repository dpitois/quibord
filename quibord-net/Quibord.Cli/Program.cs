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

        var selectedCard = SelectedCard.Qwerty;
        var state = AppState.Dashboard;

        if (isCheckMode)
        {
            AnsiConsole.Write(DashboardScreen.Create(theme, selectedCard));
            return;
        }

        Console.Write(AlternateBufferEnter);
        AnsiConsole.Cursor.Hide();

        try
        {
            while (state != AppState.Quit)
            {
                Render(state, theme, selectedCard);

                var key = Console.ReadKey(true);
                (state, selectedCard) = HandleInput(key, state, selectedCard);
            }
        }
        finally
        {
            AnsiConsole.Cursor.Show();
            Console.Write(AlternateBufferExit);
            Console.Out.Flush();
        }
    }

    static void Render(AppState state, ThemeColors theme, SelectedCard selectedCard)
    {
        AnsiConsole.Clear();

        switch (state)
        {
            case AppState.Dashboard:
                AnsiConsole.Write(DashboardScreen.Create(theme, selectedCard));
                break;
            case AppState.Help:
                AnsiConsole.Write(new Align(HelpScreen.Create(theme), HorizontalAlignment.Center, VerticalAlignment.Middle));
                break;
            case AppState.About:
                AnsiConsole.Write(new Align(AboutScreen.Create(theme), HorizontalAlignment.Center, VerticalAlignment.Middle));
                break;
        }
    }

    static (AppState NewState, SelectedCard NewSelectedCard) HandleInput(ConsoleKeyInfo key, AppState currentState, SelectedCard selectedCard)
    {
        char c = key.KeyChar;
        
        if (currentState != AppState.Dashboard)
        {
            if (key.Key == ConsoleKey.Escape || c == 'a' || c == '?')
                return (AppState.Dashboard, selectedCard);
            return (currentState, selectedCard);
        }

        // Dashboard Navigation
        var newState = currentState;
        var newSelectedCard = selectedCard;

        switch (key.Key)
        {
            case ConsoleKey.Q: newState = AppState.Quit; break;
            case ConsoleKey.A: newState = AppState.About; break;
            case ConsoleKey.Oem2 when key.Modifiers.HasFlag(ConsoleModifiers.Shift): newState = AppState.Help; break;
            
            // Arrows and hjkl
            case ConsoleKey.LeftArrow:
            case ConsoleKey.H:
                newSelectedCard = selectedCard switch
                {
                    SelectedCard.Vim => SelectedCard.Qwerty,
                    SelectedCard.Sandbox => SelectedCard.Combined,
                    _ => selectedCard
                };
                break;
            case ConsoleKey.RightArrow:
            case ConsoleKey.L:
                newSelectedCard = selectedCard switch
                {
                    SelectedCard.Qwerty => SelectedCard.Vim,
                    SelectedCard.Combined => SelectedCard.Sandbox,
                    _ => selectedCard
                };
                break;
            case ConsoleKey.UpArrow:
            case ConsoleKey.K:
                newSelectedCard = selectedCard switch
                {
                    SelectedCard.Combined => SelectedCard.Qwerty,
                    SelectedCard.Sandbox => SelectedCard.Vim,
                    _ => selectedCard
                };
                break;
            case ConsoleKey.DownArrow:
            case ConsoleKey.J:
                newSelectedCard = selectedCard switch
                {
                    SelectedCard.Qwerty => SelectedCard.Combined,
                    SelectedCard.Vim => SelectedCard.Sandbox,
                    _ => selectedCard
                };
                break;
            
            // Numbers 1-4
            case ConsoleKey.D1: newSelectedCard = SelectedCard.Qwerty; break;
            case ConsoleKey.D2: newSelectedCard = SelectedCard.Vim; break;
            case ConsoleKey.D3: newSelectedCard = SelectedCard.Combined; break;
            case ConsoleKey.D4: newSelectedCard = SelectedCard.Sandbox; break;
        }

        // Support for KeyChar fallback for '?' and other chars if needed
        if (c == 'a') newState = AppState.About;
        if (c == '?') newState = AppState.Help;
        if (c == 'q') newState = AppState.Quit;

        return (newState, newSelectedCard);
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
