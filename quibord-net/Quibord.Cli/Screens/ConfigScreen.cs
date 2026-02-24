using Quibord.Core.Models;
using Quibord.Data;
using Spectre.Console;
using Spectre.Console.Rendering;

namespace Quibord.Cli.Screens;

public static class ConfigScreen
{
    public static IRenderable Create(ThemeColors theme, AppConfig config, int selectedOption, bool editMode)
    {
        var grid = new Grid().AddColumn();
        
        var options = GetOptionsDisplay(config);

        grid.AddRow(new Text("Use Up/Down to navigate, Enter to edit, Esc to go back", theme.GetStyle("foreground")));
        grid.AddRow(Text.Empty);

        for (int i = 0; i < options.Length; i++)
        {
            bool isSelected = i == selectedOption;
            string prefix = isSelected ? (editMode ? "→ " : "> ") : "  ";
            
            var style = isSelected 
                ? new Style(theme.Background, theme.Accent) 
                : new Style(theme.Foreground);
            
            grid.AddRow(new Text($"{prefix}{options[i]}", style));
        }

        grid.AddRow(Text.Empty);
        if (editMode)
        {
            grid.AddRow(new Text("Left/Right: change value, Enter: confirm, Esc: cancel", theme.GetStyle("success")).Centered());
        }

        return new Panel(new Align(grid, HorizontalAlignment.Left, VerticalAlignment.Top))
            .Header(new PanelHeader(" Configuration "))
            .BorderColor(theme.Secondary)
            .RoundedBorder()
            .Expand();
    }

    private static string[] GetOptionsDisplay(AppConfig config)
    {
        return new[]
        {
            $"Theme: {config.Theme}",
            $"Show Keyboard: {(config.ShowKeyboard ? "Yes" : "No")}",
            $"Enable Sound: {(config.SoundEnabled ? "Yes" : "No")}",
            $"Show AZERTY Overlay: {(config.ShowAzertyOverlay ? "Yes" : "No")}",
            $"Target WPM: {config.TargetWpm}",
            $"Min Accuracy (%): {config.MinAccuracy}",
            $"Show Vim Cheatsheet: {(config.ShowCheatsheet ? "Yes" : "No")}",
            $"Vim Strict Mode: {(config.StrictMode ? "Yes" : "No")}",
            $"Language: {config.Language.ToUpper()}",
            "Reset to Defaults"
        };
    }
}
