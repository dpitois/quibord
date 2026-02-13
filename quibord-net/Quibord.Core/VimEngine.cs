using System;
using System.Collections.Generic;
using System.Linq;

namespace Quibord.Core.Engine;

public enum VimMode
{
    Normal,
    Insert,
    Visual,
    Command,
    Search
}

public record EditorState(List<string> Content, int CursorLine, int CursorCol);

public class VimEngine
{
    public VimMode Mode { get; set; } = VimMode.Normal;
    public int CursorLine { get; set; } = 0;
    public int CursorCol { get; set; } = 0;
    public List<string> Content { get; set; } = new() { "" };
    
    public string CommandBuffer { get; set; } = string.Empty;
    public string Clipboard { get; set; } = string.Empty;
    
    public char? PendingCommand { get; set; }
    public (char Operator, char Type)? PendingTextObject { get; set; }
    
    private readonly Stack<EditorState> _undoStack = new();
    private readonly Stack<EditorState> _redoStack = new();

    public VimEngine(List<string>? initialContent = null)
    {
        if (initialContent != null && initialContent.Count > 0)
        {
            Content = initialContent.ToList();
        }
    }

    public void SaveUndoState()
    {
        _undoStack.Push(new EditorState(Content.ToList(), CursorLine, CursorCol));
        if (_undoStack.Count > 100)
        {
            var list = _undoStack.ToList();
            list.RemoveAt(list.Count - 1);
            _undoStack.Clear();
            foreach (var item in Enumerable.Reverse(list)) _undoStack.Push(item);
        }
        _redoStack.Clear();
    }

    public void Undo()
    {
        if (_undoStack.TryPop(out var state))
        {
            _redoStack.Push(new EditorState(Content.ToList(), CursorLine, CursorCol));
            Content = state.Content;
            CursorLine = state.CursorLine;
            CursorCol = state.CursorCol;
        }
    }

    public void Redo()
    {
        if (_redoStack.TryPop(out var state))
        {
            _undoStack.Push(new EditorState(Content.ToList(), CursorLine, CursorCol));
            Content = state.Content;
            CursorLine = state.CursorLine;
            CursorCol = state.CursorCol;
        }
    }

    public void HandleInput(char c)
    {
        if (Mode == VimMode.Insert)
        {
            HandleInsertInput(c);
        }
        else if (Mode == VimMode.Normal)
        {
            HandleNormalInput(c);
        }
    }

    private void HandleInsertInput(char c)
    {
        if (c == '\u001b') // Escape
        {
            Mode = VimMode.Normal;
            CursorCol = Math.Max(0, CursorCol - 1);
            return;
        }

        SaveUndoState();
        string line = Content[CursorLine];
        
        if (c == '\r' || c == '\n')
        {
            string firstPart = line[..CursorCol];
            string secondPart = line[CursorCol..];
            Content[CursorLine] = firstPart;
            Content.Insert(CursorLine + 1, secondPart);
            CursorLine++;
            CursorCol = 0;
        }
        else if (c == '\b' || c == (char)127) // Backspace
        {
            if (CursorCol > 0)
            {
                Content[CursorLine] = line.Remove(CursorCol - 1, 1);
                CursorCol--;
            }
            else if (CursorLine > 0)
            {
                string prevLine = Content[CursorLine - 1];
                CursorCol = prevLine.Length;
                Content[CursorLine - 1] = prevLine + line;
                Content.RemoveAt(CursorLine);
                CursorLine--;
            }
        }
        else if (!char.IsControl(c))
        {
            Content[CursorLine] = line.Insert(CursorCol, c.ToString());
            CursorCol++;
        }
    }

    private void HandleNormalInput(char c)
    {
        if (PendingTextObject.HasValue)
        {
            // Handle text object logic later
            PendingTextObject = null;
            return;
        }

        if (PendingCommand.HasValue)
        {
            char pending = PendingCommand.Value;
            PendingCommand = null;
            
            if (c == 'i' || c == 'a')
            {
                PendingTextObject = (pending, c);
                return;
            }

            HandlePendingCommand(pending, c);
            return;
        }

        switch (c)
        {
            // Navigation
            case 'h': MoveCursor(0, -1); break;
            case 'j': MoveCursor(1, 0); break;
            case 'k': MoveCursor(-1, 0); break;
            case 'l': MoveCursor(0, 1); break;
            
            // Insert modes
            case 'i': Mode = VimMode.Insert; break;
            case 'I': CursorCol = 0; Mode = VimMode.Insert; break;
            case 'a': MoveCursor(0, 1); Mode = VimMode.Insert; break;
            case 'A': CursorCol = Content[CursorLine].Length; Mode = VimMode.Insert; break;
            case 'o': 
                SaveUndoState(); 
                Content.Insert(CursorLine + 1, ""); 
                CursorLine++; CursorCol = 0; 
                Mode = VimMode.Insert; break;
            case 'O': 
                SaveUndoState(); 
                Content.Insert(CursorLine, ""); 
                CursorCol = 0; 
                Mode = VimMode.Insert; break;

            // Simple deletions
            case 'x': 
                SaveUndoState(); 
                if (Content[CursorLine].Length > CursorCol)
                    Content[CursorLine] = Content[CursorLine].Remove(CursorCol, 1);
                break;
            
            case 'd': PendingCommand = 'd'; break;
            case 'c': PendingCommand = 'c'; break;
            case 'y': PendingCommand = 'y'; break;

            // Line nav
            case '0': CursorCol = 0; break;
            case '$': CursorCol = Math.Max(0, Content[CursorLine].Length - 1); break;
            
            // Undo/Redo
            case 'u': Undo(); break;
            case '\u0012': Redo(); break; // Ctrl+R

            case ':': Mode = VimMode.Command; break;
        }
    }

    private void HandlePendingCommand(char pending, char motion)
    {
        SaveUndoState();
        switch (pending)
        {
            case 'd':
                if (motion == 'd')
                {
                    Clipboard = Content[CursorLine];
                    Content.RemoveAt(CursorLine);
                    if (Content.Count == 0) Content.Add("");
                    CursorLine = Math.Min(CursorLine, Content.Count - 1);
                    CursorCol = 0;
                }
                break;
            case 'c':
                if (motion == 'c')
                {
                    Clipboard = Content[CursorLine];
                    Content[CursorLine] = "";
                    CursorCol = 0;
                    Mode = VimMode.Insert;
                }
                break;
        }
    }

    private void MoveCursor(int dLine, int dCol)
    {
        CursorLine = Math.Clamp(CursorLine + dLine, 0, Content.Count - 1);
        int lineLen = Content[CursorLine].Length;
        int maxCol = Mode == VimMode.Insert ? lineLen : Math.Max(0, lineLen - 1);
        CursorCol = Math.Clamp(CursorCol + dCol, 0, maxCol);
    }
}
