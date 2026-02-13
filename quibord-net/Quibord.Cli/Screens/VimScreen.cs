using Quibord.Core.Engine;
using Quibord.Core.Models;
using Spectre.Console;
using Spectre.Console.Rendering;

namespace Quibord.Cli.Screens;

public static class VimScreen
{
    public static IRenderable Create(ThemeColors theme, VimEngine engine, string title = "Vim Editor")
    {
        var layout = new Layout("Root")
            .SplitRows(
                new Layout("Header").Size(3),
                new Layout("Editor"),
                new Layout("StatusBar").Size(1)
            );

        // 1. Header
        layout["Header"].Update(
            new Panel(new Text(title, theme.GetStyle("header")).Centered())
                .BorderColor(theme.Secondary).RoundedBorder()
        );

        // 2. Editor Content
        layout["Editor"].Update(CreateEditorPanel(engine, theme));

        // 3. Status Bar
        string modeStr = engine.Mode.ToString().ToUpper();
        string posStr = $"LN {engine.CursorLine + 1}, COL {engine.CursorCol + 1}";
        string pendingStr = engine.PendingCommand.HasValue ? $" -- {engine.PendingCommand} --" : "";
        
        var grid = new Grid().AddColumns(3);
        grid.AddRow(
            new Text($"-- {modeStr} --", GetModeStyle(engine.Mode, theme)),
            new Text(pendingStr, theme.GetStyle("warning")),
            new Text(posStr, theme.GetStyle("secondary")).RightJustified()
        );
        
        layout["StatusBar"].Update(grid);

        return layout;
    }

    private static Panel CreateEditorPanel(VimEngine engine, ThemeColors theme)
    {
        var rows = new List<IRenderable>();
        
        for (int i = 0; i < engine.Content.Count; i++)
        {
            string line = engine.Content[i];
            var spans = new List<Text>();

            if (i == engine.CursorLine)
            {
                // Render line with cursor
                if (engine.CursorCol < line.Length)
                {
                    spans.Add(new Text(line[..engine.CursorCol], theme.GetStyle("foreground")));
                    spans.Add(new Text(line[engine.CursorCol].ToString(), new Style(theme.Background, theme.Accent, Decoration.Bold)));
                    spans.Add(new Text(line[(engine.CursorCol + 1)..], theme.GetStyle("foreground")));
                }
                else
                {
                    // Cursor at the end of line
                    spans.Add(new Text(line, theme.GetStyle("foreground")));
                    spans.Add(new Text(" ", new Style(theme.Background, theme.Accent, Decoration.Bold)));
                }
            }
            else
            {
                spans.Add(new Text(line, theme.GetStyle("foreground")));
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
        VimMode.Visual => theme.GetStyle("warning"),
        VimMode.Command => theme.GetStyle("accent"),
        _ => theme.GetStyle("foreground")
    };
}
