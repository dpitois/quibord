using Quibord.Core.Models;
using Spectre.Console;
using Spectre.Console.Rendering;

namespace Quibord.Cli.Widgets;

public static class VimCheatsheet
{
    public static IRenderable Create(ThemeColors theme)
    {
        var grid = new Grid().AddColumns(2);
        string accentHex = $"#{theme.Accent.R:X2}{theme.Accent.G:X2}{theme.Accent.B:X2}";
        
        grid.AddRow(new Text("Navigation", theme.GetStyle("header")), Text.Empty);
        grid.AddRow(new Markup($"[{accentHex}]h,j,k,l[/]"), new Text("Move Left, Down, Up, Right", theme.GetStyle("secondary")));
        grid.AddRow(new Markup($"[{accentHex}]w,b,e[/]"), new Text("Word forward, back, end", theme.GetStyle("secondary")));
        grid.AddRow(new Markup($"[{accentHex}]0,$[/]"), new Text("Line start, end", theme.GetStyle("secondary")));
        grid.AddRow(new Markup($"[{accentHex}]gg,G[/]"), new Text("File start, end", theme.GetStyle("secondary")));
        
        grid.AddRow(Text.Empty, Text.Empty);
        grid.AddRow(new Text("Editing", theme.GetStyle("header")), Text.Empty);
        grid.AddRow(new Markup($"[{accentHex}]i,a,o[/]"), new Text("Insert mode", theme.GetStyle("secondary")));
        grid.AddRow(new Markup($"[{accentHex}]x,dd[/]"), new Text("Delete char, line", theme.GetStyle("secondary")));
        grid.AddRow(new Markup($"[{accentHex}]u,Ctrl+r[/]"), new Text("Undo, Redo", theme.GetStyle("secondary")));

        return new Panel(grid)
            .Header(new PanelHeader(" Vim Cheatsheet "))
            .BorderColor(theme.Secondary)
            .RoundedBorder();
    }
}
