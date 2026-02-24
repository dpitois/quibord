using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.RegularExpressions;

namespace Quibord.Core.Engine;

public enum VimMode
{
    Normal, Insert, Visual, VisualLine, Command, Search
}

public enum CommandResult
{
    None,
    Quit,
    Save,
    Jump
}

public record EditorState(List<string> Content, int CursorLine, int CursorCol);

public class VimEngine
{
    public VimMode Mode { get; set; } = VimMode.Normal;
    public int CursorLine { get; set; } = 0;
    public int CursorCol { get; set; } = 0;
    public List<string> Content { get; set; } = new() { "" };
    
    public string CommandBuffer { get; set; } = string.Empty;
    public string SearchBuffer { get; set; } = string.Empty;
    public string Clipboard { get; set; } = string.Empty;
    
    public Dictionary<char, string> Registers { get; } = new();
    public bool IsRecording => RecordingRegister.HasValue;
    public char? RecordingRegister { get; private set; }
    private string _currentMacro = string.Empty;

    public (int Line, int Col)? VisualStart { get; set; }
    public char? PendingCommand { get; set; }
    public char? PendingMacroExecute { get; set; }
    public (char Operator, char Type)? PendingTextObject { get; set; }
    
    private readonly Stack<EditorState> _undoStack = new();
    private readonly Stack<EditorState> _redoStack = new();

    public VimEngine(List<string>? initialContent = null)
    {
        if (initialContent != null && initialContent.Count > 0) Content = initialContent.ToList();
    }

    public void SaveUndoState()
    {
        _undoStack.Push(new EditorState(Content.ToList(), CursorLine, CursorCol));
        if (_undoStack.Count > 100)
        {
            var list = _undoStack.ToList(); list.RemoveAt(list.Count - 1);
            _undoStack.Clear(); foreach (var item in Enumerable.Reverse(list)) _undoStack.Push(item);
        }
        _redoStack.Clear();
    }

    public void Undo()
    {
        if (_undoStack.TryPop(out var state))
        {
            _redoStack.Push(new EditorState(Content.ToList(), CursorLine, CursorCol));
            Content = state.Content; CursorLine = state.CursorLine; CursorCol = state.CursorCol;
        }
    }

    public void Redo()
    {
        if (_redoStack.TryPop(out var state))
        {
            _undoStack.Push(new EditorState(Content.ToList(), CursorLine, CursorCol));
            Content = state.Content; CursorLine = state.CursorLine; CursorCol = state.CursorCol;
        }
    }

    public CommandResult LastCommandResult { get; private set; } = CommandResult.None;

    public void HandleInput(char c)
    {
        if (IsRecording && c == 'q')
        {
            Registers[RecordingRegister!.Value] = _currentMacro;
            RecordingRegister = null;
            _currentMacro = string.Empty;
            return;
        }

        if (IsRecording)
        {
            _currentMacro += c;
        }

        HandleInputInternal(c);
    }

    private void HandleInputInternal(char c)
    {
        LastCommandResult = CommandResult.None;
        if (Mode == VimMode.Insert) HandleInsertInput(c);
        else if (Mode == VimMode.Normal) HandleNormalInput(c);
        else if (Mode == VimMode.Visual || Mode == VimMode.VisualLine) HandleVisualInput(c);
        else if (Mode == VimMode.Search) HandleSearchInput(c);
        else if (Mode == VimMode.Command) HandleCommandInput(c);
    }

    private void HandleInsertInput(char c)
    {
        if (c == '\u001b') { Mode = VimMode.Normal; CursorCol = Math.Max(0, CursorCol - 1); return; }
        string line = Content[CursorLine];
        if (c == '\r' || c == '\n') {
            Content[CursorLine] = line[..CursorCol];
            Content.Insert(CursorLine + 1, line[CursorCol..]);
            CursorLine++; CursorCol = 0;
        }
        else if (c == '\b' || c == (char)127) {
            if (CursorCol > 0) { Content[CursorLine] = line.Remove(CursorCol - 1, 1); CursorCol--; }
            else if (CursorLine > 0) {
                int oldLen = Content[CursorLine - 1].Length;
                Content[CursorLine - 1] += line;
                Content.RemoveAt(CursorLine);
                CursorLine--; CursorCol = oldLen;
            }
        }
        else if (!char.IsControl(c)) {
            Content[CursorLine] = line.Insert(CursorCol, c.ToString());
            CursorCol++;
        }
    }

    private void HandleNormalInput(char c)
    {
        if (PendingMacroExecute.HasValue)
        {
            char reg = c;
            PendingMacroExecute = null;
            if (Registers.TryGetValue(reg, out string? macro))
            {
                foreach (char mc in macro) HandleInput(mc);
            }
            return;
        }

        if (PendingTextObject.HasValue) {
            HandleTextObject(PendingTextObject.Value.Operator, PendingTextObject.Value.Type, c);
            PendingTextObject = null; return;
        }

        if (PendingCommand.HasValue) {
            char pending = PendingCommand.Value; PendingCommand = null;
            if ("dcyv".Contains(pending) && (c == 'i' || c == 'a')) { PendingTextObject = (pending, c); return; }
            HandlePendingCommand(pending, c); return;
        }

        switch (c) {
            case 'h': MoveCursor(0, -1); break;
            case 'j': MoveCursor(1, 0); break;
            case 'k': MoveCursor(-1, 0); break;
            case 'l': MoveCursor(0, 1); break;
            case 'w': MoveToNextWord(); break;
            case 'b': MoveToPrevWord(); break;
            case 'e': MoveToEndOfWord(); break;
            case '0': CursorCol = 0; break;
            case '$': CursorCol = Math.Max(0, Content[CursorLine].Length - 1); break;
            case 'i': SaveUndoState(); Mode = VimMode.Insert; break;
            case 'I': SaveUndoState(); CursorCol = 0; Mode = VimMode.Insert; break;
            case 'a': SaveUndoState(); MoveCursor(0, 1); Mode = VimMode.Insert; break;
            case 'A': SaveUndoState(); CursorCol = Content[CursorLine].Length; Mode = VimMode.Insert; break;
            case 'o': SaveUndoState(); Content.Insert(CursorLine + 1, ""); CursorLine++; CursorCol = 0; Mode = VimMode.Insert; break;
            case 'O': SaveUndoState(); Content.Insert(CursorLine, ""); CursorCol = 0; Mode = VimMode.Insert; break;
            case 'x': SaveUndoState(); if (Content[CursorLine].Length > CursorCol) Content[CursorLine] = Content[CursorLine].Remove(CursorCol, 1); break;
            case 'd': PendingCommand = 'd'; break;
            case 'c': PendingCommand = 'c'; break;
            case 'y': PendingCommand = 'y'; break;
            case 'p': Paste(); break;
            case 'v': Mode = VimMode.Visual; VisualStart = (CursorLine, CursorCol); break;
            case 'V': Mode = VimMode.VisualLine; VisualStart = (CursorLine, 0); break;
            case 'u': Undo(); break;
            case '\u0012': Redo(); break;
            case 'g': PendingCommand = 'g'; break;
            case 'G': CursorLine = Content.Count - 1; CursorCol = 0; break;
            case ':': Mode = VimMode.Command; CommandBuffer = ""; break;
            case '/': Mode = VimMode.Search; SearchBuffer = ""; break;
            case 'n': ExecuteSearch(forward: true); break;
            case 'N': ExecuteSearch(forward: false); break;
            case 'q': if (!IsRecording) PendingCommand = 'q'; break;
            case '@': PendingMacroExecute = '@'; break;
        }
    }

    private void HandleVisualInput(char c)
    {
        if (c == '\u001b') { Mode = VimMode.Normal; VisualStart = null; return; }
        switch (c) {
            case 'h': MoveCursor(0, -1); break;
            case 'j': MoveCursor(1, 0); break;
            case 'k': MoveCursor(-1, 0); break;
            case 'l': MoveCursor(0, 1); break;
            case 'w': MoveToNextWord(); break;
            case 'b': MoveToPrevWord(); break;
            case 'e': MoveToEndOfWord(); break;
            case 'd': ExecuteVisualOperation('d'); break;
            case 'c': ExecuteVisualOperation('c'); break;
            case 'y': ExecuteVisualOperation('y'); break;
        }
    }

    private void HandleSearchInput(char c)
    {
        if (c == '\u001b') { Mode = VimMode.Normal; SearchBuffer = ""; return; }
        if (c == '\r' || c == '\n') { Mode = VimMode.Normal; ExecuteSearch(forward: true); return; }
        if (c == '\b' || c == (char)127) {
            if (SearchBuffer.Length > 0) SearchBuffer = SearchBuffer[..^1];
            else { Mode = VimMode.Normal; }
            return;
        }
        if (!char.IsControl(c)) SearchBuffer += c;
    }

    private void HandleCommandInput(char c)
    {
        if (c == '\u001b') { Mode = VimMode.Normal; CommandBuffer = ""; return; }
        if (c == '\r' || c == '\n') { ExecuteCommand(); return; }
        if (c == '\b' || c == (char)127) {
            if (CommandBuffer.Length > 0) CommandBuffer = CommandBuffer[..^1];
            else { Mode = VimMode.Normal; }
            return;
        }
        if (!char.IsControl(c)) CommandBuffer += c;
    }

    private void ExecuteCommand()
    {
        string cmd = CommandBuffer.Trim();
        Mode = VimMode.Normal;
        CommandBuffer = "";

        if (cmd == "q" || cmd == "quit") LastCommandResult = CommandResult.Quit;
        else if (cmd == "w" || cmd == "write") LastCommandResult = CommandResult.Save;
        else if (int.TryParse(cmd, out int lineNum))
        {
            CursorLine = Math.Clamp(lineNum - 1, 0, Content.Count - 1);
            CursorCol = 0;
            LastCommandResult = CommandResult.Jump;
        }
    }

    private void ExecuteSearch(bool forward)
    {
        if (string.IsNullOrEmpty(SearchBuffer)) return;
        int startLine = CursorLine;
        int startCol = forward ? CursorCol + 1 : CursorCol - 1;
        for (int i = 0; i < Content.Count; i++) {
            int lineIdx = forward ? (startLine + i) % Content.Count : (startLine - i + Content.Count) % Content.Count;
            string line = Content[lineIdx];
            int matchIdx = forward 
                ? line.IndexOf(SearchBuffer, lineIdx == startLine ? Math.Min(startCol, line.Length) : 0, StringComparison.OrdinalIgnoreCase)
                : line.LastIndexOf(SearchBuffer, lineIdx == startLine ? Math.Max(0, Math.Min(startCol, line.Length - 1)) : line.Length - 1, StringComparison.OrdinalIgnoreCase);
            if (matchIdx != -1) { CursorLine = lineIdx; CursorCol = matchIdx; return; }
        }
    }

    private void ExecuteVisualOperation(char op)
    {
        if (!VisualStart.HasValue) return;
        var (sLine, sCol) = VisualStart.Value;
        var (eLine, eCol) = (CursorLine, CursorCol);
        if (sLine > eLine || (sLine == eLine && sCol > eCol)) { (sLine, eLine) = (eLine, sLine); (sCol, eCol) = (eCol, sCol); }
        if (Mode == VimMode.VisualLine) { sCol = 0; eCol = Content[eLine].Length; }
        else eCol++; 
        SaveUndoState();
        var range = new TextObjectRange(sLine, sCol, eLine, eCol, true);
        ExecuteRangeOperation(op, range);
        Mode = VimMode.Normal; VisualStart = null;
    }

    private void HandleTextObject(char op, char iOrA, char typeChar)
    {
        var type = TextObjectFinder.FromChars(iOrA, typeChar);
        if (!type.HasValue) return;
        var range = TextObjectFinder.Find(Content, CursorLine, CursorCol, type.Value);
        if (range == null) return;
        SaveUndoState();
        ExecuteRangeOperation(op, range);
    }

    private void ExecuteRangeOperation(char op, TextObjectRange range)
    {
        if (range.StartLine == range.EndLine) {
            string line = Content[range.StartLine];
            int len = Math.Min(range.EndCol, line.Length) - range.StartCol;
            if (len <= 0) return;
            Clipboard = line.Substring(range.StartCol, len);
            if (op == 'd' || op == 'c') {
                Content[range.StartLine] = line.Remove(range.StartCol, len);
                CursorCol = range.StartCol;
                if (op == 'c') Mode = VimMode.Insert;
            }
        }
    }

    private void Paste()
    {
        if (string.IsNullOrEmpty(Clipboard)) return;
        SaveUndoState();
        string line = Content[CursorLine];
        Content[CursorLine] = line.Insert(CursorCol + 1, Clipboard);
        CursorCol += Clipboard.Length;
    }

    private void HandlePendingCommand(char pending, char motion)
    {
        if (pending == 'q')
        {
            RecordingRegister = motion;
            _currentMacro = string.Empty;
            return;
        }

        if (pending == 'g')
        {
            if (motion == 'g')
            {
                CursorLine = 0;
                CursorCol = 0;
            }
            return;
        }

        SaveUndoState();
        string line = Content[CursorLine];
        switch (pending) {
            case 'd':
                if (motion == 'd') {
                    Clipboard = Content[CursorLine]; Content.RemoveAt(CursorLine);
                    if (Content.Count == 0) Content.Add("");
                    CursorLine = Math.Min(CursorLine, Content.Count - 1); CursorCol = 0;
                }
                else if (motion == '$') {
                    Clipboard = line[CursorCol..];
                    Content[CursorLine] = line[..CursorCol];
                    CursorCol = Math.Max(0, Content[CursorLine].Length - 1);
                }
                else if (motion == '0') {
                    Clipboard = line[..CursorCol];
                    Content[CursorLine] = line[CursorCol..];
                    CursorCol = 0;
                }
                break;
            case 'c':
                if (motion == 'c') {
                    Clipboard = Content[CursorLine]; Content[CursorLine] = "";
                    CursorCol = 0; Mode = VimMode.Insert;
                }
                else if (motion == '$') {
                    Clipboard = line[CursorCol..];
                    Content[CursorLine] = line[..CursorCol];
                    Mode = VimMode.Insert;
                }
                else if (motion == '0') {
                    Clipboard = line[..CursorCol];
                    Content[CursorLine] = line[CursorCol..];
                    CursorCol = 0; Mode = VimMode.Insert;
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

    private void MoveToNextWord()
    {
        string text = Content[CursorLine];
        if (CursorCol >= text.Length) return;
        int next = text.IndexOf(' ', CursorCol);
        if (next != -1) {
            while (next < text.Length && text[next] == ' ') next++;
            CursorCol = Math.Min(next, text.Length - 1);
        }
        else CursorCol = Math.Max(0, text.Length - 1);
    }

    private void MoveToPrevWord()
    {
        string text = Content[CursorLine];
        if (CursorCol == 0) return;
        int prev = text.LastIndexOf(' ', Math.Max(0, CursorCol - 2));
        if (prev != -1) CursorCol = prev + 1;
        else CursorCol = 0;
    }

    private void MoveToEndOfWord()
    {
        string text = Content[CursorLine];
        if (CursorCol >= text.Length - 1) return;
        int next = text.IndexOf(' ', CursorCol + 1);
        if (next != -1) CursorCol = next - 1;
        else CursorCol = text.Length - 1;
    }

    public bool IsInVisualSelection(int line, int col)
    {
        if (!VisualStart.HasValue) return false;
        var (sLine, sCol) = VisualStart.Value;
        var (eLine, eCol) = (CursorLine, CursorCol);
        if (sLine > eLine || (sLine == eLine && sCol > eCol)) { (sLine, eLine) = (eLine, sLine); (sCol, eCol) = (eCol, sCol); }
        if (Mode == VimMode.VisualLine) return line >= sLine && line <= eLine;
        if (line < sLine || line > eLine) return false;
        if (line > sLine && line < eLine) return true;
        if (sLine == eLine) return col >= sCol && col <= eCol;
        if (line == sLine) return col >= sCol;
        if (line == eLine) return col <= eCol;
        return false;
    }
}
