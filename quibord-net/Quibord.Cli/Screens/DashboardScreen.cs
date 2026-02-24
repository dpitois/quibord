using Quibord.Core.Models;
using Spectre.Console;
using Spectre.Console.Rendering;

namespace Quibord.Cli.Screens;

public enum SelectedCard
{
    Qwerty,
    Vim,
    Combined,
    Sandbox
}

public class ProgressBar : Renderable
{
    public int Value { get; set; }
    public int Width { get; set; } = 20;
    public bool ShowRemaining { get; set; } = true;

    protected override IEnumerable<Segment> Render(RenderOptions options, int maxWidth)
    {
        int filledWidth = (int)((Value / 100.0) * Width);
        string bar = new string('█', filledWidth) + new string('░', Width - filledWidth);
        yield return new Segment(bar, new Style(Color.Green));
        if (ShowRemaining)
            yield return new Segment($" {Value}%", Style.Plain);
    }
}

public static class DashboardScreen
{
    public static IRenderable Create(ThemeColors theme, SelectedCard selected)
    {
        var layout = new Layout("Root")
            .SplitRows(
                new Layout("Header").Size(3),
                new Layout("Main"),
                new Layout("Footer").Size(3)
            );

        layout["Main"].SplitRows(
            new Layout("Progress").Size(4),
            new Layout("Grid")
        );

        layout["Grid"].SplitColumns(
            new Layout("Left"),
            new Layout("Right")
        );

        layout["Left"].SplitRows(
            new Layout("Qwerty"),
            new Layout("Combined")
        );

        layout["Right"].SplitRows(
            new Layout("Vim"),
            new Layout("Sandbox")
        );

        // Header
        layout["Header"].Update(
            new Panel(new Text("QUIBORD .NET", theme.GetStyle("header")).Centered())
                .BorderColor(theme.Secondary).RoundedBorder()
        );

        // Progress
        layout["Progress"].Update(
            new Align(
                new Rows(
                    new Text("Global Progress", theme.GetStyle("accent")).Centered(),
                    new ProgressBar { Value = 35, Width = 60, ShowRemaining = false }
                ),
                HorizontalAlignment.Center, VerticalAlignment.Middle
            )
        );

        // Cards
        layout["Qwerty"].Update(CreateCard(" [[1]] QWERTY Training ", 
            new[] { "Home Row", "Symbols & Numbers", "Code & Practice" }, 
            "Level 1/10", 10, theme, selected == SelectedCard.Qwerty));
            
        layout["Vim"].Update(CreateCard(" [[2]] Vim Introduction ", 
            new[] { "hjkl Navigation", "Word Motions", "Text Objects" }, 
            "Lesson 1/20", 5, theme, selected == SelectedCard.Vim));
            
        layout["Combined"].Update(CreateCard(" [[3]] Combined Training ", 
            new[] { "Mix QWERTY + Vim", "Challenges" }, 
            "Challenge 1/5", 0, theme, selected == SelectedCard.Combined));
            
        layout["Sandbox"].Update(CreateCard(" [[4]] Free Practice ", 
            new[] { "Open sandbox mode", "Import your own files", "Practice with real code" }, 
            "Editor", 0, theme, selected == SelectedCard.Sandbox));

        // Footer
        layout["Footer"].Update(
            new Panel(new Text("[[s]] Statistics  [[c]] Config  [[a]] About  [[?]] Help  [[q]] Quit", theme.GetStyle("secondary")).Centered())
                .BorderColor(theme.Secondary).Border(BoxBorder.None)
        );

        return layout;
    }

    private static Panel CreateCard(string title, string[] lines, string progress, int percent, ThemeColors theme, bool isSelected)
    {
        var renderables = new List<IRenderable>();
        foreach (var line in lines)
        {
            renderables.Add(new Text(line, theme.GetStyle("foreground")).Centered());
        }
        
        renderables.Add(Text.Empty);
        renderables.Add(new Text(progress, theme.GetStyle("accent")).Centered());

        if (percent > 0)
        {
            renderables.Add(new Align(new ProgressBar { Value = percent, Width = 20, ShowRemaining = false }, HorizontalAlignment.Center));
        }

        renderables.Add(Text.Empty);
        
        var startStyle = isSelected ? theme.GetStyle("success") : theme.GetStyle("secondary");
        renderables.Add(new Text("[Enter] Start", startStyle).Centered());

        var panel = new Panel(new Rows(renderables))
            .Header(new PanelHeader(title))
            .BorderColor(isSelected ? theme.Accent : theme.Secondary)
            .Expand();

        if (isSelected)
        {
            panel.HeavyBorder();
        }
        else
        {
            panel.RoundedBorder();
        }

        return panel;
    }
}
