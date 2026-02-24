using FluentAssertions;
using Quibord.Core.Engine;
using System.Collections.Generic;
using System.Linq;
using Xunit;

namespace Quibord.Tests;

public class VimEngineTests
{
    [Fact]
    public void Constructor_ShouldInitializeWithContent()
    {
        var content = new List<string> { "line 1", "line 2" };
        var engine = new VimEngine(content);

        engine.Content.Should().HaveCount(2);
        engine.Content[0].Should().Be("line 1");
        engine.Mode.Should().Be(VimMode.Normal);
    }

    [Theory]
    [InlineData('h', 0, 0)]
    [InlineData('l', 0, 1)]
    [InlineData('j', 1, 0)]
    [InlineData('k', 0, 0)]
    public void BasicMotions_ShouldMoveCursor(char key, int expectedLine, int expectedCol)
    {
        var content = new List<string> { "abc", "def" };
        var engine = new VimEngine(content);
        
        engine.HandleInput(key);

        engine.CursorLine.Should().Be(expectedLine);
        engine.CursorCol.Should().Be(expectedCol);
    }

    [Fact]
    public void InsertMode_ShouldAddCharacters()
    {
        var engine = new VimEngine(new List<string> { "" });
        
        engine.HandleInput('i'); // enter insert mode
        engine.HandleInput('a');
        engine.HandleInput('b');
        engine.HandleInput('\u001b'); // escape to normal mode

        engine.Content[0].Should().Be("ab");
        engine.Mode.Should().Be(VimMode.Normal);
        engine.CursorCol.Should().Be(1); // cursor on last char in normal mode
    }

    [Fact]
    public void Deletion_x_ShouldRemoveCharUnderCursor()
    {
        var engine = new VimEngine(new List<string> { "abc" });
        engine.CursorCol = 1; // on 'b'

        engine.HandleInput('x');

        engine.Content[0].Should().Be("ac");
        engine.CursorCol.Should().Be(1);
    }

    [Fact]
    public void Deletion_dd_ShouldRemoveLine()
    {
        var engine = new VimEngine(new List<string> { "line 1", "line 2" });

        engine.HandleInput('d');
        engine.HandleInput('d');

        engine.Content.Should().HaveCount(1);
        engine.Content[0].Should().Be("line 2");
        engine.Clipboard.Should().Be("line 1");
    }

    [Fact]
    public void VisualMode_Selection_ShouldWork()
    {
        var engine = new VimEngine(new List<string> { "abcdef" });
        
        engine.HandleInput('v'); // enter visual
        engine.HandleInput('l');
        engine.HandleInput('l'); // select 'abc'

        engine.IsInVisualSelection(0, 0).Should().BeTrue();
        engine.IsInVisualSelection(0, 1).Should().BeTrue();
        engine.IsInVisualSelection(0, 2).Should().BeTrue();
        engine.IsInVisualSelection(0, 3).Should().BeFalse();
    }

    [Fact]
    public void Search_ShouldJumpToMatch()
    {
        var engine = new VimEngine(new List<string> { "apple", "banana", "cherry" });
        
        engine.HandleInput('/');
        engine.HandleInput('c');
        engine.HandleInput('h');
        engine.HandleInput('\r'); // enter

        engine.CursorLine.Should().Be(2);
        engine.CursorCol.Should().Be(0);
    }

    [Fact]
    public void Macros_ShouldRecordAndPlayback()
    {
        var engine = new VimEngine(new List<string> { "line1", "line2", "line3" });

        // Record macro 'a' to delete a character and move down
        // q a x j q
        engine.HandleInput('q');
        engine.HandleInput('a');
        engine.HandleInput('x');
        engine.HandleInput('j');
        engine.HandleInput('q');

        engine.Content[0].Should().Be("ine1");
        engine.CursorLine.Should().Be(1);

        // Playback macro 'a'
        // @ a
        engine.HandleInput('@');
        engine.HandleInput('a');

        engine.Content[1].Should().Be("ine2");
        engine.CursorLine.Should().Be(2);
    }

    [Fact]
    public void UndoRedo_ShouldWork()
    {
        var engine = new VimEngine(new List<string> { "original" });

        engine.HandleInput('A'); // Append at end
        engine.HandleInput(' ');
        engine.HandleInput('m');
        engine.HandleInput('o');
        engine.HandleInput('d');
        engine.HandleInput('\u001b');

        engine.Content[0].Should().Be("original mod");

        engine.HandleInput('u');
        engine.Content[0].Should().Be("original");

        engine.HandleInput('\u0012'); // Ctrl+R for redo
        engine.Content[0].Should().Be("original mod");
    }

    [Fact]
    public void WordMotions_ShouldJumpCorrectly()
    {
        var engine = new VimEngine(new List<string> { "hello world test" });

        engine.HandleInput('w');
        engine.CursorCol.Should().Be(6); // 'w'

        engine.HandleInput('w');
        engine.CursorCol.Should().Be(12); // 't'

        engine.HandleInput('b');
        engine.CursorCol.Should().Be(6); // 'w'
    }
}
