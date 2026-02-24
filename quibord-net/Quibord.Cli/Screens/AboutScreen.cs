using Quibord.Core.Models;
using Spectre.Console;
using Spectre.Console.Rendering;

namespace Quibord.Cli.Screens;

public static class AboutScreen
{
    public static IRenderable Create(ThemeColors theme)
    {
        var rows = new List<IRenderable>
        {
            new Text("AZERTY→QWERTY + Vim Trainer", theme.GetStyle("header")).Centered(),
            new Text("Version 0.1.0", theme.GetStyle("secondary")).Centered(),
            Text.Empty,
            new Text("A modern terminal-based application designed to help", theme.GetStyle("foreground")).Centered(),
            new Text("French developers transition from AZERTY to QWERTY", theme.GetStyle("foreground")).Centered(),
            new Text("layouts while mastering essential Vim commands.", theme.GetStyle("foreground")).Centered(),
            Text.Empty,
            new Markup("Developed with [red]C# 14[/] and [green]Spectre.Console[/]", theme.GetStyle("foreground")).Centered(),
            Text.Empty,
            new Text("License: MIT", theme.GetStyle("foreground")).Centered(),
            new Text("GitHub: github.com/your-repo/quibord", theme.GetStyle("foreground")).Centered(),
            Text.Empty,
            new Text("Press [Esc] or [a] to close", theme.GetStyle("secondary")).Centered()
        };

        return new Panel(new Rows(rows))
            .Header(new PanelHeader(" [[a]] About Quibord "))
            .BorderColor(theme.Accent)
            .RoundedBorder()
            .Expand();
    }
}
