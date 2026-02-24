using Spectre.Console;
using Spectre.Console.Rendering;

namespace Quibord.Cli.Screens;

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
