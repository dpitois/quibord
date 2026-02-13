using Quibord.Core.Engine;
using Quibord.Core.Models;
using Quibord.Cli.Widgets;
using Spectre.Console;
using Spectre.Console.Rendering;

namespace Quibord.Cli.Screens;

public static class QwertyScreen
{
    public static IRenderable Create(ThemeColors theme, QwertyEngine engine)
    {
        var layout = new Layout("Root")
            .SplitRows(
                new Layout("Header").Size(3),
                new Layout("Target").MinimumSize(3),
                new Layout("Input").MinimumSize(3),
                new Layout("Progress").Size(1),
                new Layout("Keyboard").Size(16), // Increased size for real keyboard
                new Layout("Stats").Size(3),
                new Layout("Footer").Size(3)
            );

        // 1. Header
        layout["Header"].Update(
            new Panel(new Text($"{engine.Lesson.Title} | Exercise {engine.CurrentExerciseIndex + 1}/{engine.Lesson.Exercises.Count}", theme.GetStyle("foreground")).Centered())
                .BorderColor(theme.Secondary).RoundedBorder()
        );

        // 2. Target Text
        layout["Target"].Update(CreateTargetPanel(engine, theme));

        // 3. User Input
        layout["Input"].Update(CreateInputPanel(engine, theme));

        // 4. Progress Bar
        float progress = (float)engine.UserInput.Length / engine.CurrentExercise.Content.Length;
        layout["Progress"].Update(new Align(new ProgressBar { Value = (int)(progress * 100), Width = 80, ShowRemaining = false }, HorizontalAlignment.Center));

        // 5. Real Keyboard Widget
        var nextChar = engine.GetNextChar();
        var errorChars = engine.Errors.Select(e => e.Pressed).Distinct();
        layout["Keyboard"].Update(new Align(new KeyboardWidget(theme, nextChar, errorChars), HorizontalAlignment.Center, VerticalAlignment.Middle));

        // 6. Stats
        layout["Stats"].Update(
            new Panel(
                new Text($"WPM: {engine.CalculateWpm():F1} | Accuracy: {engine.CalculateAccuracy():F1}% | Errors: {engine.Errors.Count}", theme.GetStyle("accent"))
                    .Centered()
            ).Header(new PanelHeader(" Statistics ")).BorderColor(theme.Secondary).RoundedBorder()
        );

        // 7. Footer
        string footerText = engine.IsComplete 
            ? "Exercise complete! [[Enter]]: Next | [[R]]: Retry | [[Esc]]: Menu"
            : "Type the text above | [[Esc]]: Menu | [[Backspace]]: Delete";
        
        layout["Footer"].Update(new Panel(new Text(footerText, theme.GetStyle("foreground")).Centered()).Border(BoxBorder.None));

        return layout;
    }

    private static IRenderable CreateTargetPanel(QwertyEngine engine, ThemeColors theme)
    {
        var content = engine.CurrentExercise.Content;
        var spans = new List<Text>();
        for (int i = 0; i < content.Length; i++)
        {
            char c = content[i];
            if (i < engine.UserInput.Length)
            {
                spans.Add(new Text(c.ToString(), new Style(theme.Foreground)));
            }
            else if (i == engine.UserInput.Length)
            {
                spans.Add(new Text(c.ToString(), new Style(theme.Background, theme.Warning, Decoration.Bold)));
            }
            else
            {
                spans.Add(new Text(c.ToString(), new Style(theme.Secondary)));
            }
        }

        return new Panel(new Align(new InlineSpans(spans), HorizontalAlignment.Left, VerticalAlignment.Top))
            .Header(new PanelHeader(" Target Text "))
            .BorderColor(theme.Secondary)
            .RoundedBorder()
            .Expand();
    }

    private static IRenderable CreateInputPanel(QwertyEngine engine, ThemeColors theme)
    {
        var spans = new List<Text>();
        var target = engine.CurrentExercise.Content;
        
        for (int i = 0; i < engine.UserInput.Length; i++)
        {
            char inputChar = engine.UserInput[i];
            char targetChar = target[i];
            
            if (inputChar == targetChar)
            {
                spans.Add(new Text(inputChar.ToString(), new Style(theme.Success)));
            }
            else
            {
                spans.Add(new Text(inputChar.ToString(), new Style(theme.Error, null, Decoration.Underline)));
            }
        }

        return new Panel(new Align(new InlineSpans(spans), HorizontalAlignment.Left, VerticalAlignment.Top))
            .Header(new PanelHeader(" Your Input "))
            .BorderColor(theme.Accent)
            .RoundedBorder()
            .Expand();
    }
}

public class InlineSpans : Renderable
{
    private readonly List<Text> _spans;
    public InlineSpans(List<Text> spans) => _spans = spans;

    protected override IEnumerable<Segment> Render(RenderOptions options, int maxWidth)
    {
        foreach (var span in _spans)
        {
            foreach (var segment in ((IRenderable)span).Render(options, maxWidth))
            {
                yield return segment;
            }
        }
    }
}
