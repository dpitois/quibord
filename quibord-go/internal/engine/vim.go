package engine

import (
	"strings"
	"unicode"
	"github.com/dpitois/quibord/quibord-go/internal/models"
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
	
	// Exercise context
	Exercise      *models.Exercise
	
	// Editor state
	Lines         []string
	CursorRow     int
	CursorCol     int
}

func NewVimEngine(ex *models.Exercise) *VimEngine {
	// Normalize line endings and split
	content := strings.ReplaceAll(ex.Content, "\r\n", "\n")
	lines := strings.Split(content, "\n")
	if len(lines) == 0 {
		lines = []string{""}
	}
	return &VimEngine{
		Mode:      ModeNormal,
		Registers: make(map[string]string),
		Lines:     lines,
		Exercise:  ex,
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
	case 'w':
		e.MoveToNextWord()
	case 'b':
		e.MoveToPrevWord()
	case 'i':
		e.Mode = ModeInsert
	case 'a':
		e.Mode = ModeInsert
		e.MoveCursor(0, 1)
	case 'I':
		e.Mode = ModeInsert
		e.CursorCol = 0
	case 'A':
		e.Mode = ModeInsert
		e.CursorCol = len([]rune(e.Lines[e.CursorRow]))
	case ':':
		e.Mode = ModeCommand
		e.CommandBuffer = ""
	case '0':
		e.CursorCol = 0
	case '$':
		e.CursorCol = e.getLineMaxCol(e.CursorRow)
	case 'x':
		e.DeleteChar()
	}
}

func (e *VimEngine) handleInsertMode(char rune) {
	lineRunes := []rune(e.Lines[e.CursorRow])
	if char == '\r' || char == '\n' {
		before := string(lineRunes[:e.CursorCol])
		after := string(lineRunes[e.CursorCol:])
		e.Lines[e.CursorRow] = before
		e.Lines = append(e.Lines[:e.CursorRow+1], append([]string{after}, e.Lines[e.CursorRow+1:]...)...)
		e.CursorRow++
		e.CursorCol = 0
		return
	}
	newLine := string(append(lineRunes[:e.CursorCol], append([]rune{char}, lineRunes[e.CursorCol:]...)...))
	e.Lines[e.CursorRow] = newLine
	e.CursorCol++
}

func (e *VimEngine) handleCommandMode(char rune) {
	if char == '\r' || char == '\n' {
		e.Mode = ModeNormal
	} else {
		e.CommandBuffer += string(char)
	}
}

func (e *VimEngine) MoveCursor(dRow, dCol int) {
	e.CursorRow += dRow
	if e.CursorRow < 0 { e.CursorRow = 0 }
	if e.CursorRow >= len(e.Lines) { e.CursorRow = len(e.Lines) - 1 }

	e.CursorCol += dCol
	if e.CursorCol < 0 { e.CursorCol = 0 }
	maxCol := e.getLineMaxCol(e.CursorRow)
	if e.CursorCol > maxCol {
		e.CursorCol = maxCol
	}
}

func (e *VimEngine) getLineMaxCol(row int) int {
	l := len([]rune(e.Lines[row]))
	if e.Mode == ModeInsert {
		return l
	}
	if l == 0 { return 0 }
	return l - 1
}

func (e *VimEngine) MoveToNextWord() {
	runes := []rune(e.Lines[e.CursorRow])
	if e.CursorCol >= len(runes)-1 {
		if e.CursorRow < len(e.Lines)-1 {
			e.CursorRow++
			e.CursorCol = 0
		}
		return
	}
	
	i := e.CursorCol
	// Skip current word
	for i < len(runes) && !unicode.IsSpace(runes[i]) { i++ }
	// Skip spaces
	for i < len(runes) && unicode.IsSpace(runes[i]) { i++ }
	
	if i < len(runes) {
		e.CursorCol = i
	} else {
		e.CursorCol = len(runes) - 1
	}
}

func (e *VimEngine) MoveToPrevWord() {
	runes := []rune(e.Lines[e.CursorRow])
	if e.CursorCol <= 0 {
		if e.CursorRow > 0 {
			e.CursorRow--
			e.CursorCol = e.getLineMaxCol(e.CursorRow)
		}
		return
	}
	
	i := e.CursorCol - 1
	// Skip spaces
	for i > 0 && unicode.IsSpace(runes[i]) { i-- }
	// Find start of word
	for i > 0 && !unicode.IsSpace(runes[i-1]) { i-- }
	
	e.CursorCol = i
}

func (e *VimEngine) DeleteChar() {
	lineRunes := []rune(e.Lines[e.CursorRow])
	if len(lineRunes) == 0 { return }
	e.Lines[e.CursorRow] = string(append(lineRunes[:e.CursorCol], lineRunes[e.CursorCol+1:]...))
	if e.CursorCol >= len([]rune(e.Lines[e.CursorRow])) && e.CursorCol > 0 {
		e.CursorCol--
	}
}

func (e *VimEngine) IsFinished() bool {
	if e.Exercise.DisplayMode == models.VimNavigationMode {
		// 1. Coordinates check
		if len(e.Exercise.TargetLineCol) >= 2 {
			if e.CursorRow == e.Exercise.TargetLineCol[0] && e.CursorCol == e.Exercise.TargetLineCol[1] {
				return true
			}
		}
		// 2. Content check (if on 'X')
		lineRunes := []rune(e.Lines[e.CursorRow])
		if e.CursorCol < len(lineRunes) && lineRunes[e.CursorCol] == 'X' {
			return true
		}
	} else {
		currentContent := strings.Join(e.Lines, "\n")
		expected := strings.TrimSpace(strings.ReplaceAll(e.Exercise.ExpectedFinalContent, "\r\n", "\n"))
		return strings.TrimSpace(currentContent) == expected
	}
	return false
}
