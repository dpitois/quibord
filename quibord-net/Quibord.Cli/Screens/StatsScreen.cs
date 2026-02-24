using Quibord.Core.Models;
using Quibord.Data;
using Quibord.Cli.Widgets;
using Spectre.Console;
using Spectre.Console.Rendering;

namespace Quibord.Cli.Screens;

public static class StatsScreen
{
    public static IRenderable Create(ThemeColors theme, StatsManager statsManager)
    {
        var progress = statsManager.Progress;
        var stats = progress.GlobalStats;

        var layout = new Layout("Root")
            .SplitRows(
                new Layout("Overview").Size(6),
                new Layout("Main"),
                new Layout("Footer").Size(3)
            );

        layout["Main"].SplitColumns(
            new Layout("Left").Ratio(4),
            new Layout("Right").Ratio(6)
        );

        layout["Left"].SplitRows(
            new Layout("Performance").Ratio(4),
            new Layout("Activity").Ratio(6)
        );

        // 1. Global Overview
        var overviewGrid = new Grid().AddColumns(3);
        overviewGrid.AddRow(
            new Markup($"[grey]Sessions:[/] [bold]{stats.TotalSessions}[/]"),
            new Markup($"[grey]Total Time:[/] [bold]{stats.TotalTimeMinutes / 60}h {stats.TotalTimeMinutes % 60}m[/]"),
            new Markup($"[grey]Streak:[/] [yellow]🔥 {progress.StreakDays} days[/]")
        );
        overviewGrid.AddRow(
            new Markup($"[grey]Exercises:[/] [bold]{stats.TotalExercisesCompleted}[/]"),
            new Markup($"[grey]Chars Typed:[/] [bold]{stats.TotalCharactersTyped}[/]"),
            Text.Empty
        );

        layout["Overview"].Update(
            new Panel(new Align(overviewGrid, HorizontalAlignment.Center, VerticalAlignment.Middle))
                .Header(new PanelHeader(" Global Overview "))
                .BorderColor(theme.Secondary).RoundedBorder()
        );

        // 2. QWERTY Performance
        var perfGrid = new Grid().AddColumn();
        perfGrid.AddRow(new Markup($"[grey]Current WPM:[/] [green bold]{stats.QwertyWpmCurrent:F1}[/]"));
        perfGrid.AddRow(new Markup($"[grey]Best WPM:[/]    [bold]{stats.QwertyWpmBest:F1}[/]"));
        perfGrid.AddRow(Text.Empty);
        perfGrid.AddRow(new Markup($"[grey]Current Acc:[/] [green bold]{stats.AccuracyCurrent:F1}%[/]"));
        perfGrid.AddRow(new Markup($"[grey]Best Acc:[/]    [bold]{stats.AccuracyBest:F1}%[/]"));

        layout["Performance"].Update(
            new Panel(new Align(perfGrid, HorizontalAlignment.Left, VerticalAlignment.Top))
                .Header(new PanelHeader(" QWERTY Performance "))
                .BorderColor(theme.Secondary).RoundedBorder()
        );

        // 3. Activity Chart
        var activityData = statsManager.GetLast7DaysActivity();
        var chart = new BarChart()
            .Width(40)
            .Label("Practice Time (mins)")
            .CenterLabel();

        foreach (var (day, mins) in activityData)
        {
            chart.AddItem(day, (int)mins, theme.Accent);
        }

        layout["Activity"].Update(
            new Panel(new Align(chart, HorizontalAlignment.Center, VerticalAlignment.Middle))
                .Header(new PanelHeader(" Last 7 Days "))
                .BorderColor(theme.Secondary).RoundedBorder()
        );

        // 4. Heatmap Keyboard
        var errorRates = statsManager.GetErrorRatesMap();
        layout["Right"].Update(
            new Panel(new Align(new KeyboardWidget(theme, heatmap: errorRates), HorizontalAlignment.Center, VerticalAlignment.Middle))
                .Header(new PanelHeader(" Error Heatmap (Physical Layout) "))
                .BorderColor(theme.Secondary).RoundedBorder()
        );

        // 5. Footer
        layout["Footer"].Update(
            new Panel(new Text("Press [Esc] to return to menu", theme.GetStyle("secondary")).Centered())
                .BorderColor(theme.Secondary).Border(BoxBorder.None)
        );

        return layout;
    }
}
