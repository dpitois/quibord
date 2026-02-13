using Quibord.Core.Engine;
using Quibord.Core.Models;
using Quibord.Cli.Widgets;
using Spectre.Console;
using Spectre.Console.Rendering;

namespace Quibord.Cli.Screens;

public static class VimLessonScreen
{
    public static IRenderable Create(ThemeColors theme, VimLessonEngine engine, bool showCheatsheet)
    {
        var root = new Layout("Root")
            .SplitRows(
                new Layout("Top").Size(3),
                new Layout("Middle"),
                new Layout("StatusBar").Size(2)
            );

        root["Top"].Update(
            new Panel(new Text($"{engine.Lesson.Title} | Exercise {engine.CurrentExerciseIndex + 1}/{engine.Lesson.Exercises.Count}", theme.GetStyle("header")).Centered())
                .BorderColor(theme.Secondary).RoundedBorder()
        );

        if (showCheatsheet)
        {
            root["Middle"].SplitColumns(
                new Layout("EditorArea").Ratio(7),
                new Layout("Cheatsheet").Ratio(3)
            );
            root["Cheatsheet"].Update(VimCheatsheet.Create(theme));
        }
        else
        {
            root["Middle"].SplitColumns(new Layout("EditorArea"));
        }

        root["EditorArea"].SplitRows(
            new Layout("Task").Size(3),
            new Layout("VimEditor")
        );

        string task = !string.IsNullOrEmpty(engine.CurrentExercise.Task) 
            ? engine.CurrentExercise.Task 
            : "Use Vim commands to complete the exercise.";
        root["Task"].Update(
            new Panel(new Text(task, theme.GetStyle("accent")).Centered())
                .BorderColor(theme.Accent).RoundedBorder()
        );

        root["VimEditor"].Update(CreateEditorPanel(engine.Vim, theme));

        // Status Bar logic with Search/Command support
        IRenderable statusBarContent;
        var v = engine.Vim;
        if (v.Mode == VimMode.Search)
        {
            statusBarContent = new Text($"/{v.SearchBuffer}", theme.GetStyle("accent"));
        }
        else if (v.Mode == VimMode.Command)
        {
            statusBarContent = new Text($":{v.CommandBuffer}", theme.GetStyle("accent"));
        }
        else
        {
            string modeStr = v.Mode.ToString().ToUpper();
            string recordingStr = v.IsRecording ? $"recording @{v.RecordingRegister}" : "";
            string posStr = $"LN {v.CursorLine + 1}, COL {v.CursorCol + 1}";
            string footerText = engine.IsComplete ? "[Enter] Next Exercise | [Ctrl+R] Retry" : "[Esc] Menu | [Ctrl+R] Retry";
            
            string statsStr = $"Keys: {engine.CurrentKeystrokes}";
            if (engine.CurrentExercise.OptimalKeystrokes.HasValue)
            {
                statsStr += $" | Efficiency: {engine.CalculateEfficiency()}%";
            }

            var grid = new Grid().AddColumns(3);
            grid.AddRow(
                new Text($"-- {modeStr} -- {recordingStr}", GetModeStyle(v.Mode, theme)),
                new Rows(
                    new Text(footerText, theme.GetStyle("secondary")).Centered(),
                    new Text(statsStr, theme.GetStyle("accent")).Centered()
                ),
                new Text(posStr, theme.GetStyle("secondary")).RightJustified()
            );
            statusBarContent = grid;
        }
        
        root["StatusBar"].Update(statusBarContent);

        return root;
    }

    private static Panel CreateEditorPanel(VimEngine engine, ThemeColors theme)
    {
        var rows = new List<IRenderable>();
        var visualStyle = new Style(theme.Background, theme.Accent);
        var cursorStyle = new Style(theme.Background, theme.Highlight, Decoration.Bold);

        for (int i = 0; i < engine.Content.Count; i++)
        {
            string line = engine.Content[i];
            var spans = new List<Text>();

            for (int j = 0; j <= line.Length; j++)
            {
                bool isCursor = i == engine.CursorLine && j == engine.CursorCol;
                bool isVisual = engine.IsInVisualSelection(i, j);
                char c = j < line.Length ? line[j] : ' ';

                if (j == line.Length && !isCursor && !isVisual) continue;

                var style = isCursor ? cursorStyle : (isVisual ? visualStyle : theme.GetStyle("foreground"));
                spans.Add(new Text(c.ToString(), style));
            }

            rows.Add(new InlineSpans(spans));
        }

        return new Panel(new Rows(rows))
            .BorderColor(theme.Secondary)
            .RoundedBorder()
            .Expand();
    }

    private static Style GetModeStyle(VimMode mode, ThemeColors theme) => mode switch
    {
        VimMode.Insert => theme.GetStyle("success"),
        VimMode.Visual or VimMode.VisualLine => theme.GetStyle("warning"),
        VimMode.Command or VimMode.Search => theme.GetStyle("accent"),
        _ => theme.GetStyle("foreground")
    };
}
