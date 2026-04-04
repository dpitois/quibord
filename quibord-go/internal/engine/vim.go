package engine

import (
	"strings"
)

type VimMode int

const (
	ModeNormal VimMode = iota
	ModeInsert
	ModeVisual
	ModeVisualLine
	ModeCommand
)

type VimEngine struct {
	Mode          VimMode
	CommandBuffer string
	Registers     map[string]string

	// Editor state
	Lines     []string
	CursorRow int
	CursorCol int

	// Selection state
	VisualAnchorRow int
	VisualAnchorCol int
}

func NewVimEngine(content string) *VimEngine {
	lines := strings.Split(content, "\n")
	if len(lines) == 0 {
		lines = []string{""}
	}
	return &VimEngine{
		Mode:      ModeNormal,
		Registers: make(map[string]string),
		Lines:     lines,
	}
}

func (e *VimEngine) HandleInput(char rune) {
	switch e.Mode {
	case ModeNormal:
		e.handleNormalMode(char)
	case ModeInsert:
		e.handleInsertMode(char)
	case ModeCommand:
		e.handleCommandMode(char)
	}
}

func (e *VimEngine) handleNormalMode(char rune) {
	switch char {
	case 'h':
		e.MoveCursor(0, -1)
	case 'j':
		e.MoveCursor(1, 0)
	case 'k':
		e.MoveCursor(-1, 0)
	case 'l':
		e.MoveCursor(0, 1)
	case 'i':
		e.Mode = ModeInsert
	case ':':
		e.Mode = ModeCommand
		e.CommandBuffer = ""
	case 'w':
		e.MoveToNextWord()
	case 'b':
		e.MoveToPrevWord()
	case '0':
		e.CursorCol = 0
	case '$':
		e.CursorCol = e.getLineLen(e.CursorRow) - 1
		if e.CursorCol < 0 {
			e.CursorCol = 0
		}
	case 'x':
		e.DeleteChar()
	}
}

func (e *VimEngine) handleInsertMode(char rune) {
	// Simple insertion logic
	line := e.Lines[e.CursorRow]
	e.Lines[e.CursorRow] = line[:e.CursorCol] + string(char) + line[e.CursorCol:]
	e.CursorCol++
}

func (e *VimEngine) handleCommandMode(char rune) {
	if char == '\r' || char == '\n' {
		e.ExecuteCommand()
		e.Mode = ModeNormal
	} else {
		e.CommandBuffer += string(char)
	}
}

func (e *VimEngine) MoveCursor(dRow, dCol int) {
	e.CursorRow += dRow
	if e.CursorRow < 0 {
		e.CursorRow = 0
	}
	if e.CursorRow >= len(e.Lines) {
		e.CursorRow = len(e.Lines) - 1
	}

	e.CursorCol += dCol
	if e.CursorCol < 0 {
		e.CursorCol = 0
	}
	lineLen := e.getLineLen(e.CursorRow)
	if e.CursorCol >= lineLen && lineLen > 0 {
		e.CursorCol = lineLen - 1
	} else if lineLen == 0 {
		e.CursorCol = 0
	}
}

func (e *VimEngine) getLineLen(row int) int {
	if row < 0 || row >= len(e.Lines) {
		return 0
	}
	return len([]rune(e.Lines[row]))
}

func (e *VimEngine) MoveToNextWord() {
	// Basic word motion logic
	// ... to be implemented more precisely
}

func (e *VimEngine) MoveToPrevWord() {
	// ... to be implemented
}

func (e *VimEngine) DeleteChar() {
	lineLen := e.getLineLen(e.CursorRow)
	if lineLen == 0 {
		return
	}

	lineRunes := []rune(e.Lines[e.CursorRow])
	e.Lines[e.CursorRow] = string(append(lineRunes[:e.CursorCol], lineRunes[e.CursorCol+1:]...))

	if e.CursorCol >= len(e.Lines[e.CursorRow]) && e.CursorCol > 0 {
		e.CursorCol--
	}
}

func (e *VimEngine) ExecuteCommand() {
	switch e.CommandBuffer {
	case "q":
		// Handle quit via msg or state
	}
}
