using Spectre.Console;

namespace Quibord.Core.Models;

public record ThemeColors(
    string Name,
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
        Name: "Dracula",
        Background: new Color(40, 42, 54),
        Foreground: new Color(248, 248, 242),
        Accent: new Color(139, 233, 253),
        Success: new Color(80, 250, 123),
        Error: new Color(255, 85, 85),
        Warning: new Color(241, 250, 140),
        Secondary: new Color(189, 147, 249),
        Highlight: new Color(255, 121, 198)
    );

    public static readonly ThemeColors Gruvbox = new(
        Name: "Gruvbox",
        Background: new Color(40, 40, 40),
        Foreground: new Color(235, 219, 178),
        Accent: new Color(131, 165, 152),
        Success: new Color(184, 187, 38),
        Error: new Color(204, 36, 29),
        Warning: new Color(215, 153, 33),
        Secondary: new Color(177, 98, 134),
        Highlight: new Color(249, 38, 114)
    );

    public static readonly ThemeColors Nord = new(
        Name: "Nord",
        Background: new Color(46, 52, 64),
        Foreground: new Color(216, 222, 233),
        Accent: new Color(136, 192, 208),
        Success: new Color(163, 190, 140),
        Error: new Color(191, 97, 106),
        Warning: new Color(235, 203, 139),
        Secondary: new Color(129, 161, 193),
        Highlight: new Color(180, 142, 173)
    );

    public static readonly ThemeColors Monokai = new(
        Name: "Monokai",
        Background: new Color(39, 40, 34),
        Foreground: new Color(248, 248, 242),
        Accent: new Color(103, 214, 202),
        Success: new Color(166, 226, 46),
        Error: new Color(249, 38, 114),
        Warning: new Color(253, 151, 31),
        Secondary: new Color(189, 147, 249),
        Highlight: new Color(255, 121, 198)
    );

    public static readonly List<ThemeColors> All = new() { Dracula, Gruvbox, Nord, Monokai };

    public static ThemeColors GetTheme(string name) => 
        All.FirstOrDefault(t => t.Name.Equals(name, StringComparison.OrdinalIgnoreCase)) ?? Dracula;

    public static Style GetStyle(this ThemeColors theme, string type) => type switch
    {
        "header" => new Style(theme.Highlight, null, Decoration.Bold),
        "accent" => new Style(theme.Accent),
        "success" => new Style(theme.Success, null, Decoration.Bold),
        "error" => new Style(theme.Error),
        "secondary" => new Style(theme.Secondary),
        "warning" => new Style(theme.Warning),
        _ => new Style(theme.Foreground)
    };
}
