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
                new Layout("StatusBar").Size(1)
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

        string modeStr = engine.Vim.Mode.ToString().ToUpper();
        string posStr = $"LN {engine.Vim.CursorLine + 1}, COL {engine.Vim.CursorCol + 1}";
        string footerText = engine.IsComplete ? "[Enter] Next Exercise | [R] Retry" : "[Esc] Menu";
        
        var grid = new Grid().AddColumns(3);
        grid.AddRow(
            new Text($"-- {modeStr} --", GetModeStyle(engine.Vim.Mode, theme)),
            new Text(footerText, theme.GetStyle("secondary")).Centered(),
            new Text(posStr, theme.GetStyle("secondary")).RightJustified()
        );
        root["StatusBar"].Update(grid);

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
        VimMode.Command => theme.GetStyle("accent"),
        _ => theme.GetStyle("foreground")
    };
}
