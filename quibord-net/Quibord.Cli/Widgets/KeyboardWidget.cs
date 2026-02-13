using Quibord.Core.Models;
using Spectre.Console;
using Spectre.Console.Rendering;

namespace Quibord.Cli.Widgets;

public class KeyboardWidget : Renderable
{
    private readonly char? _highlightKey;
    private readonly HashSet<char> _errorKeys;
    private readonly Dictionary<char, double>? _heatmap;
    private readonly ThemeColors _theme;
    private readonly bool _showAzerty;

    private record KeyDef(string Label, char? Code, int Width, string? AzertyLabel = null);

    public KeyboardWidget(ThemeColors theme, char? highlightKey = null, IEnumerable<char>? errorKeys = null, Dictionary<char, double>? heatmap = null, bool showAzerty = false)
    {
        _theme = theme;
        _highlightKey = highlightKey.HasValue ? char.ToLower(highlightKey.Value) : null;
        _errorKeys = errorKeys != null 
            ? new HashSet<char>(errorKeys.Select(char.ToLower)) 
            : new HashSet<char>();
        _heatmap = heatmap?.ToDictionary(kvp => char.ToLower(kvp.Key), kvp => kvp.Value);
        _showAzerty = showAzerty;
    }

    protected override IEnumerable<Segment> Render(RenderOptions options, int maxWidth)
    {
        var rows = GetLayout();
        var segments = new List<Segment>();

        foreach (var row in rows)
        {
            segments.AddRange(RenderRowBorder(row, "┌", "─", "┐", "┬"));
            segments.Add(Segment.LineBreak);

            segments.AddRange(RenderRowContent(row));
            segments.Add(Segment.LineBreak);

            segments.AddRange(RenderRowBorder(row, "└", "─", "┘", "┴"));
            segments.Add(Segment.LineBreak);
        }

        return segments;
    }

    private List<Segment> RenderRowBorder(List<KeyDef> row, string left, string mid, string right, string sep)
    {
        var result = new List<Segment>();
        var style = new Style(_theme.Secondary);

        result.Add(new Segment(left, style));
        for (int i = 0; i < row.Count; i++)
        {
            result.Add(new Segment(new string(mid[0], row[i].Width - 2), style));
            if (i < row.Count - 1)
                result.Add(new Segment(sep, style));
        }
        result.Add(new Segment(right, style));
        return result;
    }

    private List<Segment> RenderRowContent(List<KeyDef> row)
    {
        var result = new List<Segment>();
        var borderStyle = new Style(_theme.Secondary);

        result.Add(new Segment("│", borderStyle));
        foreach (var key in row)
        {
            var keyStyle = GetKeyStyle(key.Code);
            string label = key.Label;
            string? azerty = _showAzerty ? key.AzertyLabel : null;
            
            int padding = key.Width - 2;
            
            if (!string.IsNullOrEmpty(azerty) && azerty != label)
            {
                // Show QWERTY and AZERTY in the same key
                // Format: "Q/A"
                string combined = $"{label}/{azerty}";
                int leftPad = (padding - combined.Length) / 2;
                int rightPad = padding - combined.Length - leftPad;
                
                result.Add(new Segment(new string(' ', leftPad), keyStyle));
                result.Add(new Segment(label, keyStyle));
                result.Add(new Segment("/", new Style(_theme.Secondary)));
                result.Add(new Segment(azerty, new Style(_theme.Accent)));
                result.Add(new Segment(new string(' ', rightPad), keyStyle));
            }
            else
            {
                int leftPad = (padding - label.Length) / 2;
                int rightPad = padding - label.Length - leftPad;

                result.Add(new Segment(new string(' ', leftPad), keyStyle));
                result.Add(new Segment(label, keyStyle));
                result.Add(new Segment(new string(' ', rightPad), keyStyle));
            }
            
            result.Add(new Segment("│", borderStyle));
        }
        return result;
    }

    private Style GetKeyStyle(char? code)
    {
        if (code.HasValue)
        {
            char c = char.ToLower(code.Value);
            
            // Heatmap priority
            if (_heatmap != null && _heatmap.TryGetValue(c, out double errorRate))
            {
                if (errorRate > 0.2) return new Style(Color.Black, Color.Red, Decoration.Bold);
                if (errorRate > 0.1) return new Style(Color.Black, Color.Orange1, Decoration.Bold);
                if (errorRate > 0.05) return new Style(Color.Black, Color.Yellow, Decoration.Bold);
                if (errorRate > 0) return new Style(Color.Black, Color.Green, Decoration.Bold);
            }

            if (c == _highlightKey)
                return new Style(_theme.Background, _theme.Success, Decoration.Bold);
            if (_errorKeys.Contains(c))
                return new Style(_theme.Error, null, Decoration.Bold);
        }
        return new Style(_theme.Foreground);
    }

    private List<List<KeyDef>> GetLayout()
    {
        return new List<List<KeyDef>>
        {
            new() {
                new("`", '`', 5, "²"), new("1", '1', 5, "&"), new("2", '2', 5, "é"), new("3", '3', 5, "\""), new("4", '4', 5, "'"),
                new("5", '5', 5, "("), new("6", '6', 5, "-"), new("7", '7', 5, "è"), new("8", '8', 5, "_"), new("9", '9', 5, "ç"),
                new("0", '0', 5, "à"), new("-", '-', 5, ")"), new("=", '=', 5, "="), new("Bksp", null, 9)
            },
            new() {
                new("Tab", null, 8), new("Q", 'q', 5, "A"), new("W", 'w', 5, "Z"), new("E", 'e', 5), new("R", 'r', 5),
                new("T", 't', 5), new("Y", 'y', 5), new("U", 'u', 5), new("I", 'i', 5), new("O", 'o', 5),
                new("P", 'p', 5), new("[", '[', 5, "^"), new("]", ']', 5, "$"), new("\\", '\\', 6, "*")
            },
            new() {
                new("Caps", null, 10), new("A", 'a', 5, "Q"), new("S", 's', 5), new("D", 'd', 5), new("F", 'f', 5),
                new("G", 'g', 5), new("H", 'h', 5), new("J", 'j', 5), new("K", 'k', 5), new("L", 'l', 5),
                new(";", ';', 5, "M"), new("'", '\'', 5, "ù"), new("Enter", null, 9)
            },
            new() {
                new("Shift", null, 13), new("Z", 'z', 5, "W"), new("X", 'x', 5), new("C", 'c', 5), new("V", 'v', 5),
                new("B", 'b', 5), new("N", 'n', 5), new("M", 'm', 5, ","), new(",", ',', 5, ";"), new(".", '.', 5, ":"),
                new("/", '/', 5, "!"), new("Shift", null, 11)
            },
            new() {
                new("", null, 22), new("Space", ' ', 30), new("", null, 22)
            }
        };
    }
}
