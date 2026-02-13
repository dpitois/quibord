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
    VimEditor,
    VimLesson,
    Config,
    Stats,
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
        
        // 1. Try local path (for production/releases)
        string baseDir = AppDomain.CurrentDomain.BaseDirectory;
        string dataPath = Path.Combine(baseDir, "data");
        string lessonsPath = Path.Combine(dataPath, "lessons");

        // 2. If not found, try dev path
        if (!Directory.Exists(lessonsPath))
        {
            string rootPath = FindRootPath();
            dataPath = Path.Combine(rootPath, "quibord-net", "data");
            lessonsPath = Path.Combine(rootPath, "quibord-rs", "data", "lessons");
        }

        var configManager = new ConfigManager(dataPath);
        var statsManager = new StatsManager(dataPath);
        var lessonManager = new LessonManager();
        
        if (Directory.Exists(lessonsPath))
            lessonManager.LoadFromDirectory(lessonsPath);

        var selectedCard = SelectedCard.Qwerty;
        var state = AppState.Dashboard;
        var currentLessons = new List<Lesson>();
        var selectedLessonIndex = 0;
        var selectedConfigOption = 0;
        var configEditMode = false;
        var showQuitConfirmation = false;
        
        QwertyEngine? qwertyEngine = null;
        VimEngine? vimEngine = null;
        VimLessonEngine? vimLessonEngine = null;

        if (isCheckMode)
        {
            AnsiConsole.Write(DashboardScreen.Create(Themes.GetTheme(configManager.Config.Theme), selectedCard));
            return;
        }

        Console.Write(AlternateBufferEnter);
        AnsiConsole.Cursor.Hide();

        try
        {
            while (state != AppState.Quit)
            {
                var theme = Themes.GetTheme(configManager.Config.Theme);
                
                if (AnsiConsole.Console.Profile.Width < 80 || AnsiConsole.Console.Profile.Height < 24)
                {
                    AnsiConsole.Clear();
                    AnsiConsole.Write(new Align(
                        new Panel(new Text($"Terminal too small! ({AnsiConsole.Console.Profile.Width}x{AnsiConsole.Console.Profile.Height})\nMinimum size: 80x24\nPlease resize your terminal to continue.", theme.GetStyle("error")).Centered())
                            .BorderColor(theme.Error).RoundedBorder().Header(" Warning "),
                        HorizontalAlignment.Center, VerticalAlignment.Middle
                    ));
                    Thread.Sleep(100);
                    if (Console.KeyAvailable) Console.ReadKey(true);
                    continue;
                }

                Render(state, theme, configManager.Config, statsManager, selectedCard, currentLessons, selectedLessonIndex, selectedConfigOption, configEditMode, showQuitConfirmation, qwertyEngine, vimEngine, vimLessonEngine);

                var key = Console.ReadKey(true);
                var oldState = state;
                (state, selectedCard, selectedLessonIndex, currentLessons, qwertyEngine, vimEngine, vimLessonEngine, selectedConfigOption, configEditMode, showQuitConfirmation) = 
                    HandleInput(key, state, selectedCard, selectedLessonIndex, currentLessons, qwertyEngine, vimEngine, vimLessonEngine, selectedConfigOption, configEditMode, showQuitConfirmation, lessonManager, configManager, statsManager);

                if ((oldState == AppState.Qwerty || oldState == AppState.VimLesson) && state == AppState.LessonSelection)
                {
                    RecordSession(oldState, qwertyEngine, vimLessonEngine, statsManager);
                }
            }
        }
        catch (Exception ex)
        {
            AnsiConsole.Cursor.Show();
            Console.Write(AlternateBufferExit);
            AnsiConsole.WriteException(ex);
            Console.WriteLine("\nPress any key to exit...");
            Console.ReadKey(true);
        }
        finally
        {
            AnsiConsole.Cursor.Show();
            Console.Write(AlternateBufferExit);
            Console.Out.Flush();
        }
    }

    static void RecordSession(AppState state, QwertyEngine? qwerty, VimLessonEngine? vim, StatsManager statsManager)
    {
        Session session;
        if (state == AppState.Qwerty && qwerty != null)
        {
            session = new Session(
                LessonId: qwerty.Lesson.Id,
                Date: DateTime.UtcNow,
                DurationSeconds: (uint)qwerty.Timer.Elapsed.TotalSeconds,
                ExercisesCompleted: (uint)qwerty.CurrentExerciseIndex + 1,
                TotalCharacters: (uint)qwerty.UserInput.Length,
                WpmAvg: qwerty.CalculateWpm(),
                WpmMax: qwerty.CalculateWpm(),
                AccuracyAvg: qwerty.CalculateAccuracy(),
                Errors: qwerty.Errors
            );
        }
        else if (state == AppState.VimLesson && vim != null)
        {
            session = new Session(
                LessonId: vim.Lesson.Id,
                Date: DateTime.UtcNow,
                DurationSeconds: (uint)vim.Timer.Elapsed.TotalSeconds,
                ExercisesCompleted: (uint)vim.CurrentExerciseIndex + 1,
                TotalCharacters: 0,
                WpmAvg: 0,
                WpmMax: 0,
                AccuracyAvg: 0,
                Errors: new List<KeyError>()
            );
        }
        else return;

        statsManager.RecordSession(session);
    }

    static void Render(AppState state, ThemeColors theme, AppConfig config, StatsManager statsManager, SelectedCard selectedCard, List<Lesson> lessons, int lessonIndex, int configOption, bool editMode, bool showQuitConfirmation, QwertyEngine? qwertyEngine, VimEngine? vimEngine, VimLessonEngine? vimLessonEngine)
    {
        AnsiConsole.Clear();

        IRenderable mainContent = state switch
        {
            AppState.Dashboard => DashboardScreen.Create(theme, selectedCard),
            AppState.LessonSelection => LessonSelectionScreen.Create(theme, lessons, lessonIndex, statsManager),
            AppState.Qwerty => qwertyEngine != null ? QwertyScreen.Create(theme, qwertyEngine, config.ShowAzertyOverlay) : new Text("Error: No engine"),
            AppState.VimEditor => vimEngine != null ? VimScreen.Create(theme, vimEngine, "Sandbox Mode") : new Text("Error: No engine"),
            AppState.VimLesson => vimLessonEngine != null ? VimLessonScreen.Create(theme, vimLessonEngine, config.ShowCheatsheet) : new Text("Error: No engine"),
            AppState.Config => ConfigScreen.Create(theme, config, configOption, editMode),
            AppState.Stats => StatsScreen.Create(theme, statsManager),
            AppState.Help => new Align(HelpScreen.Create(theme), HorizontalAlignment.Center, VerticalAlignment.Middle),
            AppState.About => new Align(AboutScreen.Create(theme), HorizontalAlignment.Center, VerticalAlignment.Middle),
            _ => new Text("Exiting...")
        };

        if (showQuitConfirmation)
        {
            var modal = new Align(
                ConfirmationScreen.Create(theme, "Quit Application", $"Are you sure you want to quit?{Environment.NewLine}Any unsaved progress will be lost."),
                HorizontalAlignment.Center, VerticalAlignment.Middle
            );
            AnsiConsole.Write(modal);
        }
        else
        {
            AnsiConsole.Write(mainContent);
        }
    }

    static (AppState NewState, SelectedCard NewSelectedCard, int NewLessonIndex, List<Lesson> NewLessons, QwertyEngine? NewQwertyEngine, VimEngine? NewVimEngine, VimLessonEngine? NewVimLessonEngine, int NewConfigOption, bool NewEditMode, bool NewShowQuit) 
        HandleInput(ConsoleKeyInfo key, AppState currentState, SelectedCard selectedCard, int lessonIndex, List<Lesson> lessons, QwertyEngine? qwertyEngine, VimEngine? vimEngine, VimLessonEngine? vimLessonEngine, int configOption, bool editMode, bool showQuit, LessonManager lessonManager, ConfigManager configManager, StatsManager statsManager)
    {
        char c = key.KeyChar;
        var newState = currentState;
        var newSelectedCard = selectedCard;
        var newLessonIndex = lessonIndex;
        var newLessons = lessons;
        var newQwertyEngine = qwertyEngine;
        var newVimEngine = vimEngine;
        var newVimLessonEngine = vimLessonEngine;
        var newConfigOption = configOption;
        var newEditMode = editMode;
        var newShowQuit = showQuit;

        if (newShowQuit)
        {
            char lc = char.ToLower(c);
            if (lc == 'y' || key.Key == ConsoleKey.Enter) newState = AppState.Quit;
            else if (lc == 'n' || key.Key == ConsoleKey.Escape) newShowQuit = false;
            return (newState, newSelectedCard, newLessonIndex, newLessons, newQwertyEngine, newVimEngine, newVimLessonEngine, newConfigOption, newEditMode, newShowQuit);
        }

        if (currentState == AppState.Dashboard)
        {
            switch (key.Key)
            {
                case ConsoleKey.Q: newShowQuit = true; break;
                case ConsoleKey.A: newState = AppState.About; break;
                case ConsoleKey.C: newState = AppState.Config; break;
                case ConsoleKey.S: newState = AppState.Stats; break;
                case ConsoleKey.Oem2 when key.Modifiers.HasFlag(ConsoleModifiers.Shift): newState = AppState.Help; break;
                case ConsoleKey.Enter:
                    if (selectedCard == SelectedCard.Sandbox) {
                        newState = AppState.VimEditor;
                        newVimEngine = new VimEngine(new List<string> { "Welcome to Sandbox Mode!", "This is a basic Vim editor.", "Press 'i' to insert, 'Esc' for Normal mode." });
                    }
                    else {
                        newState = AppState.LessonSelection;
                        newLessons = selectedCard switch {
                            SelectedCard.Qwerty => lessonManager.GetQwertyLessons(),
                            SelectedCard.Vim => lessonManager.GetVimLessons(),
                            _ => lessonManager.GetAllLessons().Where(l => l.Category == LessonCategory.Combined).ToList()
                        };
                        newLessonIndex = 0;
                    }
                    break;
                case ConsoleKey.LeftArrow: case ConsoleKey.H:
                    newSelectedCard = selectedCard switch { SelectedCard.Vim => SelectedCard.Qwerty, SelectedCard.Sandbox => SelectedCard.Combined, _ => selectedCard };
                    break;
                case ConsoleKey.RightArrow: case ConsoleKey.L:
                    newSelectedCard = selectedCard switch { SelectedCard.Qwerty => SelectedCard.Vim, SelectedCard.Combined => SelectedCard.Sandbox, _ => selectedCard };
                    break;
                case ConsoleKey.UpArrow: case ConsoleKey.K:
                    newSelectedCard = selectedCard switch { SelectedCard.Combined => SelectedCard.Qwerty, SelectedCard.Sandbox => SelectedCard.Vim, _ => selectedCard };
                    break;
                case ConsoleKey.DownArrow: case ConsoleKey.J:
                    newSelectedCard = selectedCard switch { SelectedCard.Qwerty => SelectedCard.Combined, SelectedCard.Vim => SelectedCard.Sandbox, _ => selectedCard };
                    break;
            }
            char lc = char.ToLower(c);
            if (lc == 'a') newState = AppState.About;
            if (c == '?') newState = AppState.Help;
            if (lc == 'c') newState = AppState.Config;
            if (lc == 's') newState = AppState.Stats;
            if (lc == 'q') newShowQuit = true;
        }
        else if (currentState == AppState.LessonSelection)
        {
            switch (key.Key)
            {
                case ConsoleKey.Escape: newState = AppState.Dashboard; break;
                case ConsoleKey.UpArrow: case ConsoleKey.K: newLessonIndex = Math.Max(0, lessonIndex - 1); break;
                case ConsoleKey.DownArrow: case ConsoleKey.J: newLessonIndex = Math.Min(lessons.Count - 1, lessonIndex + 1); break;
                case ConsoleKey.Enter:
                    if (lessons.Count > lessonIndex) {
                        var lesson = lessons[lessonIndex];
                        if (lesson.Category.ToString().StartsWith("Vim") || lesson.Category == LessonCategory.Combined)
                        {
                            newState = AppState.VimLesson;
                            newVimLessonEngine = new VimLessonEngine(lesson, configManager.Config.StrictMode);
                        }
                        else
                        {
                            newState = AppState.Qwerty;
                            newQwertyEngine = new QwertyEngine(lesson);
                        }
                    }
                    break;
            }
        }
        else if (currentState == AppState.VimLesson && newVimLessonEngine != null)
        {
            if (key.Key == ConsoleKey.Escape && newVimLessonEngine.Vim.Mode == VimMode.Normal)
                newState = AppState.LessonSelection;
            else if (key.Key == ConsoleKey.Enter && newVimLessonEngine.IsComplete)
            {
                if (!newVimLessonEngine.NextExercise()) newState = AppState.LessonSelection;
            }
            else if (key.Modifiers.HasFlag(ConsoleModifiers.Control) && key.Key == ConsoleKey.R)
            {
                newVimLessonEngine.ResetCurrentExercise();
            }
            else
            {
                if (key.Key == ConsoleKey.Backspace) newVimLessonEngine.HandleInput('\b');
                else if (key.Key == ConsoleKey.Enter) newVimLessonEngine.HandleInput('\n');
                else if (key.Key == ConsoleKey.Escape) newVimLessonEngine.HandleInput('\u001b');
                else if (!char.IsControl(c) || c == '\u001b') newVimLessonEngine.HandleInput(c);

                if (newVimLessonEngine.Vim.LastCommandResult == CommandResult.Quit)
                    newState = AppState.LessonSelection;
            }
        }
        else if (currentState == AppState.VimEditor && newVimEngine != null)
        {
            if (key.Key == ConsoleKey.Escape && newVimEngine.Mode == VimMode.Normal)
                newState = AppState.Dashboard;
            else
            {
                if (key.Key == ConsoleKey.Backspace) newVimEngine.HandleInput('\b');
                else if (key.Key == ConsoleKey.Enter) newVimEngine.HandleInput('\n');
                else if (key.Key == ConsoleKey.Escape) newVimEngine.HandleInput('\u001b');
                else if (!char.IsControl(c) || c == '\u001b') newVimEngine.HandleInput(c);

                if (newVimEngine.LastCommandResult == CommandResult.Quit)
                    newState = AppState.Dashboard;
            }
        }
        else if (currentState == AppState.Config)
        {
            if (key.Key == ConsoleKey.Escape) { if (newEditMode) newEditMode = false; else newState = AppState.Dashboard; }
            else if ((key.Key == ConsoleKey.UpArrow || key.Key == ConsoleKey.K) && !newEditMode) newConfigOption = Math.Max(0, configOption - 1);
            else if ((key.Key == ConsoleKey.DownArrow || key.Key == ConsoleKey.J) && !newEditMode) newConfigOption = Math.Min(9, configOption + 1);
            else if (key.Key == ConsoleKey.Enter) { if (newConfigOption == 9) { configManager.ResetToDefaults(); newEditMode = false; } else newEditMode = !newEditMode; }
            else if (newEditMode && (key.Key is ConsoleKey.LeftArrow or ConsoleKey.RightArrow or ConsoleKey.H or ConsoleKey.L)) HandleConfigChange(configOption, key.Key is ConsoleKey.RightArrow or ConsoleKey.L, configManager);
        }
        else if (currentState == AppState.Qwerty && newQwertyEngine != null)
        {
            if (key.Key == ConsoleKey.Escape) newState = AppState.LessonSelection;
            else if (key.Key == ConsoleKey.Backspace) newQwertyEngine.HandleBackspace();
            else if (key.Key == ConsoleKey.Enter && newQwertyEngine.IsComplete) {
                if (!newQwertyEngine.NextExercise()) newState = AppState.LessonSelection;
            }
            else if (key.Key == ConsoleKey.R && newQwertyEngine.IsComplete) newQwertyEngine.ResetCurrentExercise();
            else if (!char.IsControl(c)) newQwertyEngine.HandleInput(c);
        }
        else
        {
            char lc = char.ToLower(c);
            if (key.Key == ConsoleKey.Escape || lc == 'a' || c == '?' || lc == 'c' || lc == 's') newState = AppState.Dashboard;
        }

        return (newState, newSelectedCard, newLessonIndex, newLessons, newQwertyEngine, newVimEngine, newVimLessonEngine, newConfigOption, newEditMode, newShowQuit);
    }

    private static void HandleConfigChange(int option, bool next, ConfigManager configManager)
    {
        var config = configManager.Config;
        switch (option)
        {
            case 0: 
                var themes = Themes.All;
                int currentIdx = themes.FindIndex(t => t.Name == config.Theme);
                int newIdx = next ? (currentIdx + 1) % themes.Count : (currentIdx - 1 + themes.Count) % themes.Count;
                config.Theme = themes[newIdx].Name;
                break;
            case 1: config.ShowKeyboard = !config.ShowKeyboard; break;
            case 2: config.SoundEnabled = !config.SoundEnabled; break;
            case 3: config.ShowAzertyOverlay = !config.ShowAzertyOverlay; break;
            case 4: config.TargetWpm = (uint)Math.Clamp((int)config.TargetWpm + (next ? 5 : -5), 10, 200); break;
            case 5: config.MinAccuracy = Math.Clamp(config.MinAccuracy + (next ? 5 : -5), 50, 100); break;
            case 6: config.ShowCheatsheet = !config.ShowCheatsheet; break;
            case 7: config.StrictMode = !config.StrictMode; break;
            case 8: config.Language = config.Language == "fr" ? "en" : "fr"; break;
        }
        configManager.Save();
    }

    static string FindRootPath()
    {
        var currentDir = new DirectoryInfo(Directory.GetCurrentDirectory());
        while (currentDir != null)
        {
            if (Directory.Exists(Path.Combine(currentDir.FullName, "quibord-rs"))) return currentDir.FullName;
            currentDir = currentDir.Parent;
        }
        return Directory.GetCurrentDirectory();
    }
}
