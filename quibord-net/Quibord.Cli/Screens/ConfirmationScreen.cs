using Quibord.Core.Models;
using Spectre.Console;
using Spectre.Console.Rendering;

namespace Quibord.Cli.Screens;

public static class ConfirmationScreen
{
    public static IRenderable Create(ThemeColors theme, string title, string message)
    {
        var content = new List<IRenderable>
        {
            new Text(message, theme.GetStyle("foreground")).Centered(),
            Text.Empty,
            new Markup($" [green][[y]] Yes[/]   [red][[n]] No[/] ", theme.GetStyle("foreground")).Centered()
        };

        var panel = new Panel(new Rows(content))
            .Header(new PanelHeader($" {title} "))
            .BorderColor(theme.Accent)
            .HeavyBorder()
            .Expand();

        // Wrap in a fixed-size container to look like a modal
        return new Padder(panel).Padding(10, 2);
    }
}
