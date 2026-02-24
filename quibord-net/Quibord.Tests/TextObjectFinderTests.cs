using FluentAssertions;
using Quibord.Core.Engine;
using System.Collections.Generic;
using Xunit;

namespace Quibord.Tests;

public class TextObjectFinderTests
{
    [Fact]
    public void FindWord_Inner_ShouldReturnWordRange()
    {
        var content = new List<string> { "hello world example" };
        var range = TextObjectFinder.Find(content, 0, 8, TextObjectType.InnerWord); // inside 'world'

        range.Should().NotBeNull();
        range!.StartLine.Should().Be(0);
        range.StartCol.Should().Be(6);
        range.EndLine.Should().Be(0);
        range.EndCol.Should().Be(11);
    }

    [Fact]
    public void FindWord_Around_ShouldIncludeSpace()
    {
        var content = new List<string> { "hello world example" };
        var range = TextObjectFinder.Find(content, 0, 8, TextObjectType.AroundWord);

        range.Should().NotBeNull();
        range!.StartCol.Should().Be(6);
        range.EndCol.Should().Be(12); // includes space after 'world'
    }

    [Fact]
    public void FindDoubleQuotes_Inner_ShouldReturnContentOnly()
    {
        var content = new List<string> { "say \"hello\" now" };
        var range = TextObjectFinder.Find(content, 0, 6, TextObjectType.InnerDoubleQuote);

        range.Should().NotBeNull();
        range!.StartCol.Should().Be(5);
        range.EndCol.Should().Be(10);
    }

    [Fact]
    public void FindDoubleQuotes_Around_ShouldIncludeQuotes()
    {
        var content = new List<string> { "say \"hello\" now" };
        var range = TextObjectFinder.Find(content, 0, 6, TextObjectType.AroundDoubleQuote);

        range.Should().NotBeNull();
        range!.StartCol.Should().Be(4);
        range.EndCol.Should().Be(11);
    }

    [Fact]
    public void FindParens_Inner_Nested_ShouldReturnInnermost()
    {
        var content = new List<string> { "func(arg1, (arg2))" };
        var range = TextObjectFinder.Find(content, 0, 13, TextObjectType.InnerParen); // inside (arg2)

        range.Should().NotBeNull();
        range!.StartCol.Should().Be(12);
        range.EndCol.Should().Be(16);
    }
}
