using Quibord.Core.Models;
using Quibord.Data;
using Spectre.Console;
using Spectre.Console.Rendering;

namespace Quibord.Cli;

class Program
{
    static void Main(string[] args)
    {
        var theme = Themes.Dracula;
        var lessonManager = new LessonManager();
        string lessonsPath = FindLessonsPath();
        
        if (!string.IsNullOrEmpty(lessonsPath))
            lessonManager.LoadFromDirectory(lessonsPath);

        // Layout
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
            new Panel(
                new Text("QUIBORD .NET", theme.GetStyle("header"))
                    .Centered()
            ).BorderColor(theme.Secondary).Border(BoxBorder.Rounded)
        );

        // Progress
        layout["Progress"].Update(
            new Align(
                new Rows(
                    new Text("Global Progress", theme.GetStyle("accent")).Centered(),
                    new ProgressBar { Value = 35, Width = 60, ShowRemaining = false }
                ),
                HorizontalAlignment.Center,
                VerticalAlignment.Middle
            )
        );

        // Cards
        layout["Qwerty"].Update(CreateCard(" [[1]] QWERTY Training ", "Home Row\nSymbols & Numbers\nCode & Practice", "Level 1/10", 10, theme));
        layout["Vim"].Update(CreateCard(" [[2]] Vim Introduction ", "hjkl Navigation\nWord Motions\nText Objects", "Lesson 1/20", 5, theme));
        layout["Combined"].Update(CreateCard(" [[3]] Combined Training ", "Mix QWERTY + Vim\nChallenges", "Challenge 1/5", 0, theme));
        layout["Sandbox"].Update(CreateCard(" [[4]] Free Practice ", "Open sandbox mode\nImport your own files\nPractice with real code", "Editor", 0, theme));

        // Footer
        layout["Footer"].Update(
            new Panel(
                new Text("[[s]] Statistics  [[c]] Config  [[a]] About  [[q]] Quit", theme.GetStyle("secondary"))
                    .Centered()
            ).BorderColor(theme.Secondary).Border(BoxBorder.None)
        );

        AnsiConsole.Clear();
        AnsiConsole.Write(layout);
        
        if (!args.Contains("--check"))
        {
            AnsiConsole.MarkupLine("\n[grey]Experimental port: Press any key to exit...[/]");
            Console.ReadKey();
        }
    }

    static Panel CreateCard(string title, string content, string progress, int percent, ThemeColors theme)
    {
        var rows = new List<IRenderable>
        {
            new Text(content, theme.GetStyle("foreground")).Centered(),
            new Text("\n" + progress, theme.GetStyle("accent")).Centered()
        };

        if (percent > 0)
        {
            rows.Add(new Align(new ProgressBar { Value = percent, Width = 20, ShowRemaining = false }, HorizontalAlignment.Center));
        }

        rows.Add(new Text("\n[Enter] Start", theme.GetStyle("success")).Centered());

        return new Panel(new Rows(rows))
            .Header(new PanelHeader(title))
            .BorderColor(theme.Secondary)
            .Expand();
    }

    static string FindLessonsPath()
    {
        var currentDir = new DirectoryInfo(Directory.GetCurrentDirectory());
        while (currentDir != null)
        {
            var potentialPath = Path.Combine(currentDir.FullName, "quibord-rs", "data", "lessons");
            if (Directory.Exists(potentialPath)) return potentialPath;
            currentDir = currentDir.Parent;
        }
        return "";
    }
}

// Simple ProgressBar implementation for Spectre.Console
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
