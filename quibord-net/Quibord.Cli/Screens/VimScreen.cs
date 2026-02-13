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

        layout["Header"].Update(
            new Panel(new Text(title, theme.GetStyle("header")).Centered())
                .BorderColor(theme.Secondary).RoundedBorder()
        );

        layout["Editor"].Update(CreateEditorPanel(engine, theme));

        // Status Bar logic with Search support
        IRenderable statusBarContent;
        if (engine.Mode == VimMode.Search)
        {
            statusBarContent = new Text($"/{engine.SearchBuffer}", theme.GetStyle("accent"));
        }
        else if (engine.Mode == VimMode.Command)
        {
            statusBarContent = new Text($":{engine.CommandBuffer}", theme.GetStyle("accent"));
        }
        else
        {
            string modeStr = engine.Mode.ToString().ToUpper();
            string posStr = $"LN {engine.CursorLine + 1}, COL {engine.CursorCol + 1}";
            string recordingStr = engine.IsRecording ? $"recording @{engine.RecordingRegister}" : "";
            string pendingStr = engine.PendingCommand.HasValue ? $" -- {engine.PendingCommand} --" : "";
            
            var grid = new Grid().AddColumns(3);
            grid.AddRow(
                new Text($"-- {modeStr} -- {recordingStr}", GetModeStyle(engine.Mode, theme)),
                new Text(pendingStr, theme.GetStyle("warning")),
                new Text(posStr, theme.GetStyle("secondary")).RightJustified()
            );
            statusBarContent = grid;
        }
        
        layout["StatusBar"].Update(statusBarContent);

        return layout;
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
