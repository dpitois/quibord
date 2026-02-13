using Quibord.Core.Models;
using Quibord.Core.Engine;
using Quibord.Data;
using Quibord.Cli.Screens;
using Spectre.Console;
using Spectre.Console.Rendering;

namespace Quibord.Cli;

enum AppState
{
    Dashboard,
    LessonSelection,
    Qwerty,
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
        var currentLessons = new List<Lesson>();
        var selectedLessonIndex = 0;
        QwertyEngine? qwertyEngine = null;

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
                Render(state, theme, selectedCard, currentLessons, selectedLessonIndex, qwertyEngine);

                var key = Console.ReadKey(true);
                (state, selectedCard, selectedLessonIndex, currentLessons, qwertyEngine) = 
                    HandleInput(key, state, selectedCard, selectedLessonIndex, currentLessons, qwertyEngine, lessonManager);
            }
        }
        finally
        {
            AnsiConsole.Cursor.Show();
            Console.Write(AlternateBufferExit);
            Console.Out.Flush();
        }
    }

    static void Render(AppState state, ThemeColors theme, SelectedCard selectedCard, List<Lesson> lessons, int lessonIndex, QwertyEngine? qwertyEngine)
    {
        AnsiConsole.Clear();

        switch (state)
        {
            case AppState.Dashboard:
                AnsiConsole.Write(DashboardScreen.Create(theme, selectedCard));
                break;
            case AppState.LessonSelection:
                AnsiConsole.Write(LessonSelectionScreen.Create(theme, lessons, lessonIndex));
                break;
            case AppState.Qwerty:
                if (qwertyEngine != null)
                    AnsiConsole.Write(QwertyScreen.Create(theme, qwertyEngine));
                break;
            case AppState.Help:
                AnsiConsole.Write(new Align(HelpScreen.Create(theme), HorizontalAlignment.Center, VerticalAlignment.Middle));
                break;
            case AppState.About:
                AnsiConsole.Write(new Align(AboutScreen.Create(theme), HorizontalAlignment.Center, VerticalAlignment.Middle));
                break;
        }
    }

    static (AppState NewState, SelectedCard NewSelectedCard, int NewLessonIndex, List<Lesson> NewLessons, QwertyEngine? NewQwertyEngine) 
        HandleInput(ConsoleKeyInfo key, AppState currentState, SelectedCard selectedCard, int lessonIndex, List<Lesson> lessons, QwertyEngine? qwertyEngine, LessonManager lessonManager)
    {
        char c = key.KeyChar;
        var newState = currentState;
        var newSelectedCard = selectedCard;
        var newLessonIndex = lessonIndex;
        var newLessons = lessons;
        var newQwertyEngine = qwertyEngine;

        if (currentState == AppState.Dashboard)
        {
            switch (key.Key)
            {
                case ConsoleKey.Q: newState = AppState.Quit; break;
                case ConsoleKey.A: newState = AppState.About; break;
                case ConsoleKey.Oem2 when key.Modifiers.HasFlag(ConsoleModifiers.Shift): newState = AppState.Help; break;
                case ConsoleKey.Enter:
                    if (selectedCard == SelectedCard.Sandbox)
                    {
                        // Launch sandbox directly when implemented
                    }
                    else
                    {
                        newState = AppState.LessonSelection;
                        newLessons = selectedCard switch {
                            SelectedCard.Qwerty => lessonManager.GetQwertyLessons(),
                            SelectedCard.Vim => lessonManager.GetVimLessons(),
                            SelectedCard.Combined => lessonManager.GetAllLessons().Where(l => l.Category == LessonCategory.Combined).ToList(),
                            _ => new List<Lesson>()
                        };
                        newLessonIndex = 0;
                    }
                    break;
                
                case ConsoleKey.LeftArrow:
                case ConsoleKey.H:
                    newSelectedCard = selectedCard switch {
                        SelectedCard.Vim => SelectedCard.Qwerty,
                        SelectedCard.Sandbox => SelectedCard.Combined,
                        _ => selectedCard
                    };
                    break;
                case ConsoleKey.RightArrow:
                case ConsoleKey.L:
                    newSelectedCard = selectedCard switch {
                        SelectedCard.Qwerty => SelectedCard.Vim,
                        SelectedCard.Combined => SelectedCard.Sandbox,
                        _ => selectedCard
                    };
                    break;
                case ConsoleKey.UpArrow:
                case ConsoleKey.K:
                    newSelectedCard = selectedCard switch {
                        SelectedCard.Combined => SelectedCard.Qwerty,
                        SelectedCard.Sandbox => SelectedCard.Vim,
                        _ => selectedCard
                    };
                    break;
                case ConsoleKey.DownArrow:
                case ConsoleKey.J:
                    newSelectedCard = selectedCard switch {
                        SelectedCard.Qwerty => SelectedCard.Combined,
                        SelectedCard.Vim => SelectedCard.Sandbox,
                        _ => selectedCard
                    };
                    break;
                case ConsoleKey.D1: newSelectedCard = SelectedCard.Qwerty; break;
                case ConsoleKey.D2: newSelectedCard = SelectedCard.Vim; break;
                case ConsoleKey.D3: newSelectedCard = SelectedCard.Combined; break;
                case ConsoleKey.D4: newSelectedCard = SelectedCard.Sandbox; break;
            }
            if (c == 'a') newState = AppState.About;
            if (c == '?') newState = AppState.Help;
            if (c == 'q') newState = AppState.Quit;
        }
        else if (currentState == AppState.LessonSelection)
        {
            switch (key.Key)
            {
                case ConsoleKey.Escape: newState = AppState.Dashboard; break;
                case ConsoleKey.UpArrow:
                case ConsoleKey.K:
                    newLessonIndex = Math.Max(0, lessonIndex - 1);
                    break;
                case ConsoleKey.DownArrow:
                case ConsoleKey.J:
                    newLessonIndex = Math.Min(lessons.Count - 1, lessonIndex + 1);
                    break;
                case ConsoleKey.Enter:
                    if (lessons.Count > lessonIndex)
                    {
                        newState = AppState.Qwerty; // Assume Qwerty for now
                        newQwertyEngine = new QwertyEngine(lessons[lessonIndex]);
                    }
                    break;
            }
        }
        else if (currentState == AppState.Qwerty && newQwertyEngine != null)
        {
            if (key.Key == ConsoleKey.Escape)
            {
                newState = AppState.LessonSelection;
            }
            else if (key.Key == ConsoleKey.Backspace)
            {
                newQwertyEngine.HandleBackspace();
            }
            else if (key.Key == ConsoleKey.Enter && newQwertyEngine.IsComplete)
            {
                if (!newQwertyEngine.NextExercise())
                {
                    newState = AppState.LessonSelection;
                }
            }
            else if (key.Key == ConsoleKey.R && newQwertyEngine.IsComplete)
            {
                newQwertyEngine.ResetCurrentExercise();
            }
            else if (!char.IsControl(c))
            {
                newQwertyEngine.HandleInput(c);
            }
        }
        else // Help or About
        {
            if (key.Key == ConsoleKey.Escape || c == 'a' || c == '?')
                newState = AppState.Dashboard;
        }

        return (newState, newSelectedCard, newLessonIndex, newLessons, newQwertyEngine);
    }

    static string FindLessonsPath()
    {
        var currentDir = new DirectoryInfo(Directory.GetCurrentDirectory());
        while (currentDir != null)
        {
            var potentialPath = Path.Combine(currentDir.FullName, "quibord-rs", "data", "lessons");
            if (Directory.Exists(potentialPath)) return potentialPath;
            
            potentialPath = Path.Combine(currentDir.FullName, "data", "lessons");
            if (Directory.Exists(potentialPath)) return potentialPath;

            currentDir = currentDir.Parent;
        }
        return "";
    }
}
