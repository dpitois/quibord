using Quibord.Core.Models;
using Spectre.Console;
using Spectre.Console.Rendering;

namespace Quibord.Cli.Screens;

public static class LessonSelectionScreen
{
    public static IRenderable Create(ThemeColors theme, List<Lesson> lessons, int selectedIndex)
    {
        var layout = new Layout("Root")
            .SplitColumns(
                new Layout("List").Ratio(4),
                new Layout("Details").Ratio(6)
            );

        // 1. Lesson List
        var listRows = new List<IRenderable>();
        if (lessons.Count == 0)
        {
            listRows.Add(new Text("No lessons found", new Style(theme.Error)).Centered());
        }
        else
        {
            for (int i = 0; i < lessons.Count; i++)
            {
                var lesson = lessons[i];
                bool isSelected = i == selectedIndex;
                
                var style = isSelected 
                    ? new Style(theme.Background, theme.Accent) 
                    : new Style(theme.Foreground);
                
                string prefix = isSelected ? "> " : "  ";
                listRows.Add(new Text($"{prefix}{lesson.Level:00}. {lesson.Title}", style));
            }
        }

        layout["List"].Update(
            new Panel(new Rows(listRows))
                .Header(new PanelHeader(" Select a Lesson "))
                .BorderColor(theme.Secondary)
                .RoundedBorder()
                .Expand()
        );

        // 2. Lesson Details
        if (selectedIndex >= 0 && selectedIndex < lessons.Count)
        {
            layout["Details"].Update(CreateDetailsPanel(lessons[selectedIndex], theme));
        }
        else
        {
            layout["Details"].Update(
                new Panel(new Align(new Text("Select a lesson from the list\nto see details", theme.GetStyle("secondary")), HorizontalAlignment.Center, VerticalAlignment.Middle))
                    .BorderColor(theme.Secondary)
                    .RoundedBorder()
                    .Expand()
            );
        }

        return layout;
    }

    private static Panel CreateDetailsPanel(Lesson lesson, ThemeColors theme)
    {
        var content = new List<IRenderable>();

        // Meta Info - Using hex string format directly
        string highlightHex = $"#{theme.Highlight.R:X2}{theme.Highlight.G:X2}{theme.Highlight.B:X2}";
        content.Add(new Markup($"[grey]Track:[/] [bold {highlightHex}]{lesson.Category}[/] | [grey]Level:[/] [bold {highlightHex}]{lesson.Level}[/]"));
        content.Add(Text.Empty);

        // Description
        content.Add(new Text(lesson.Description, theme.GetStyle("foreground")));
        content.Add(Text.Empty);

        // Stats
        var grid = new Grid().AddColumns(2);
        grid.AddRow(new Markup("[grey]• Duration:[/]"), new Text($"~{lesson.EstimatedDurationMinutes} min"));
        grid.AddRow(new Markup("[grey]• Exercises:[/]"), new Text($"{lesson.Exercises.Count}"));
        grid.AddRow(new Markup("[grey]• Target WPM:[/]"), new Text($"{lesson.TargetWpm}", theme.GetStyle("success")));
        grid.AddRow(new Markup("[grey]• Target Acc:[/]"), new Text($"{lesson.TargetAccuracy}%", theme.GetStyle("success")));
        content.Add(grid);

        // Focus Keys
        if (lesson.FocusKeys.Count > 0)
        {
            content.Add(Text.Empty);
            content.Add(new Text("Focus Keys:", theme.GetStyle("warning")));
            content.Add(new Text(string.Join(" ", lesson.FocusKeys.Select(k => $"[{k}]")), theme.GetStyle("accent")));
        }

        content.Add(Text.Empty);
        content.Add(new Text("Press [Enter] to Start | [Esc] to Back", theme.GetStyle("secondary")).Centered());

        return new Panel(new Rows(content))
            .Header(new PanelHeader($" Details: {lesson.Title} "))
            .BorderColor(theme.Accent)
            .RoundedBorder()
            .Expand();
    }
}
