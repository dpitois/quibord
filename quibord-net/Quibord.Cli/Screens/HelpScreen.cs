using Quibord.Core.Models;
using Spectre.Console;
using Spectre.Console.Rendering;

namespace Quibord.Cli.Screens;

public static class HelpScreen
{
    public static IRenderable Create(ThemeColors theme)
    {
        var grid = new Grid().AddColumn();

        grid.AddRow(new Text(" GLOBAL COMMANDS ", theme.GetStyle("header")));
        grid.AddRow(new Markup(" [red][[q]][/]      - Quit application"));
        grid.AddRow(new Markup(" [blue][[Esc]][/]    - Return to previous menu / Dashboard"));
        grid.AddRow(new Markup(" [blue][[?]][/]      - Show this help screen"));
        
        grid.AddRow(Text.Empty);
        grid.AddRow(new Text(" DASHBOARD NAVIGATION ", theme.GetStyle("header")));
        grid.AddRow(new Markup(" [aqua][[1]]-[[4]][/]  - Quick mode selection"));
        grid.AddRow(new Markup(" [aqua][[Arrows]][/] - Navigate between cards"));
        grid.AddRow(new Markup(" [green][[Enter]][/]  - Activate selected card"));
        
        grid.AddRow(Text.Empty);
        grid.AddRow(new Text(" TRAINING MODES ", theme.GetStyle("header")));
        grid.AddRow(new Markup(" [aqua][[Qwerty]][/] - Type the text as shown. Red keys are errors."));
        grid.AddRow(new Markup(" [aqua][[Vim]][/]    - Use Vim commands to achieve the target state."));

        grid.AddRow(Text.Empty);
        grid.AddRow(new Text("Press [Esc] or [?] to close", theme.GetStyle("secondary")).Centered());

        return new Panel(grid)
            .Header(new PanelHeader(" [[?]] Help - Keyboard Shortcuts "))
            .BorderColor(theme.Accent)
            .RoundedBorder()
            .Expand();
    }
}
