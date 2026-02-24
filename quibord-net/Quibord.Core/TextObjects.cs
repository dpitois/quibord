using System;
using System.Collections.Generic;
using System.Linq;

namespace Quibord.Core.Engine;

public enum TextObjectType
{
    InnerWord, AroundWord,
    InnerDoubleQuote, AroundDoubleQuote,
    InnerSingleQuote, AroundSingleQuote,
    InnerBacktick, AroundBacktick,
    InnerParen, AroundParen,
    InnerBracket, AroundBracket,
    InnerBrace, AroundBrace,
    InnerAngle, AroundAngle
}

public record TextObjectRange(
    int StartLine, int StartCol,
    int EndLine, int EndCol,
    bool IncludesDelimiters
);

public static class TextObjectFinder
{
    public static TextObjectType? FromChars(char first, char second)
    {
        if (first == 'i')
        {
            return second switch
            {
                'w' => TextObjectType.InnerWord,
                '"' => TextObjectType.InnerDoubleQuote,
                '\'' => TextObjectType.InnerSingleQuote,
                '`' => TextObjectType.InnerBacktick,
                '(' or ')' => TextObjectType.InnerParen,
                '[' or ']' => TextObjectType.InnerBracket,
                '{' or '}' => TextObjectType.InnerBrace,
                '<' or '>' => TextObjectType.InnerAngle,
                _ => null
            };
        }
        if (first == 'a')
        {
            return second switch
            {
                'w' => TextObjectType.AroundWord,
                '"' => TextObjectType.AroundDoubleQuote,
                '\'' => TextObjectType.AroundSingleQuote,
                '`' => TextObjectType.AroundBacktick,
                '(' or ')' => TextObjectType.AroundParen,
                '[' or ']' => TextObjectType.AroundBracket,
                '{' or '}' => TextObjectType.AroundBrace,
                '<' or '>' => TextObjectType.AroundAngle,
                _ => null
            };
        }
        return null;
    }

    public static TextObjectRange? Find(List<string> content, int line, int col, TextObjectType type)
    {
        return type switch
        {
            TextObjectType.InnerWord or TextObjectType.AroundWord => FindWord(content, line, col, type == TextObjectType.AroundWord),
            TextObjectType.InnerDoubleQuote or TextObjectType.AroundDoubleQuote => FindDelimited(content, line, col, '"', '"', type == TextObjectType.AroundDoubleQuote),
            TextObjectType.InnerSingleQuote or TextObjectType.AroundSingleQuote => FindDelimited(content, line, col, '\'', '\'', type == TextObjectType.AroundSingleQuote),
            TextObjectType.InnerBacktick or TextObjectType.AroundBacktick => FindDelimited(content, line, col, '`', '`', type == TextObjectType.AroundBacktick),
            TextObjectType.InnerParen or TextObjectType.AroundParen => FindDelimited(content, line, col, '(', ')', type == TextObjectType.AroundParen),
            TextObjectType.InnerBracket or TextObjectType.AroundBracket => FindDelimited(content, line, col, '[', ']', type == TextObjectType.AroundBracket),
            TextObjectType.InnerBrace or TextObjectType.AroundBrace => FindDelimited(content, line, col, '{', '}', type == TextObjectType.AroundBrace),
            TextObjectType.InnerAngle or TextObjectType.AroundAngle => FindDelimited(content, line, col, '<', '>', type == TextObjectType.AroundAngle),
            _ => null
        };
    }

    private static TextObjectRange? FindWord(List<string> content, int line, int col, bool includeSpace)
    {
        if (line >= content.Count || col >= content[line].Length) return null;
        string text = content[line];
        
        int start = col;
        int end = col;

        while (start > 0 && IsWordChar(text[start - 1])) start--;
        while (end < text.Length && IsWordChar(text[end])) end++;

        if (includeSpace && end < text.Length && text[end] == ' ') end++;

        return new TextObjectRange(line, start, line, end, includeSpace);
    }

    private static bool IsWordChar(char c) => char.IsLetterOrDigit(c) || c == '_';

    private static TextObjectRange? FindDelimited(List<string> content, int line, int col, char open, char close, bool includeDelims)
    {
        if (line >= content.Count) return null;
        string text = content[line];
        var pairs = new List<(int Start, int End)>();
        bool sameDelim = open == close;

        if (sameDelim)
        {
            int i = 0;
            while (i < text.Length)
            {
                if (text[i] == open)
                {
                    int next = text.IndexOf(close, i + 1);
                    if (next != -1)
                    {
                        pairs.Add((i, next));
                        i = next + 1;
                        continue;
                    }
                }
                i++;
            }
        }
        else
        {
            for (int i = 0; i < text.Length; i++)
            {
                if (text[i] == open)
                {
                    int depth = 1;
                    for (int j = i + 1; j < text.Length; j++)
                    {
                        if (text[j] == open) depth++;
                        else if (text[j] == close) depth--;
                        
                        if (depth == 0)
                        {
                            pairs.Add((i, j));
                            break;
                        }
                    }
                }
            }
        }

        var match = pairs
            .Where(p => col > p.Start && col <= p.End)
            .OrderBy(p => p.End - p.Start)
            .FirstOrDefault();

        if (match == default && sameDelim) return null; 
        if (match == default && !pairs.Any(p => col > p.Start && col <= p.End)) return null;

        return new TextObjectRange(
            line, includeDelims ? match.Start : match.Start + 1,
            line, includeDelims ? match.End + 1 : match.End,
            includeDelims
        );
    }
}
