using Spectre.Console;

namespace Quibord.Core.Models;

public record ThemeColors(
    Color Background,
    Color Foreground,
    Color Accent,
    Color Success,
    Color Error,
    Color Warning,
    Color Secondary,
    Color Highlight
);

public static class Themes
{
    public static readonly ThemeColors Dracula = new(
        Background: new Color(40, 42, 54),
        Foreground: new Color(248, 248, 242),
        Accent: new Color(139, 233, 253),
        Success: new Color(80, 250, 123),
        Error: new Color(255, 85, 85),
        Warning: new Color(241, 250, 140),
        Secondary: new Color(189, 147, 249),
        Highlight: new Color(255, 121, 198)
    );

    public static ThemeColors GetTheme(string name) => name.ToLower() switch
    {
        "dracula" => Dracula,
        _ => Dracula
    };

    public static Style GetStyle(this ThemeColors theme, string type) => type switch
    {
        "header" => new Style(theme.Highlight, null, Decoration.Bold),
        "accent" => new Style(theme.Accent),
        "success" => new Style(theme.Success, null, Decoration.Bold),
        "error" => new Style(theme.Error),
        "secondary" => new Style(theme.Secondary),
        _ => new Style(theme.Foreground)
    };
}
