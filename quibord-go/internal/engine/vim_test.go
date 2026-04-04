package engine

import (
	"testing"
	"github.com/dpitois/quibord/quibord-go/internal/models"
)

func TestVimEngine_Navigation(t *testing.T) {
	ex := &models.Exercise{
		Content: "line 1\nline 2",
		DisplayMode: models.VimNavigationMode,
	}
	e := NewVimEngine(ex)

	// Test initial position
	if e.CursorRow != 0 || e.CursorCol != 0 {
		t.Errorf("expected (0,0), got (%d,%d)", e.CursorRow, e.CursorCol)
	}

	// Test j (down)
	e.HandleInput('j')
	if e.CursorRow != 1 {
		t.Errorf("expected row 1, got %d", e.CursorRow)
	}

	// Test l (right)
	e.HandleInput('l')
	if e.CursorCol != 1 {
		t.Errorf("expected col 1, got %d", e.CursorCol)
	}

	// Test k (up)
	e.HandleInput('k')
	if e.CursorRow != 0 {
		t.Errorf("expected row 0, got %d", e.CursorRow)
	}

	// Test h (left)
	e.HandleInput('h')
	if e.CursorCol != 0 {
		t.Errorf("expected col 0, got %d", e.CursorCol)
	}
}

func TestVimEngine_Modes(t *testing.T) {
	ex := &models.Exercise{
		Content: "test",
		ExpectedFinalContent: "test",
		DisplayMode: models.VimCommandMode,
	}
	e := NewVimEngine(ex)

	// Start in Normal
	if e.Mode != ModeNormal {
		t.Errorf("expected Normal mode, got %v", e.Mode)
	}

	// Switch to Insert
	e.HandleInput('i')
	if e.Mode != ModeInsert {
		t.Errorf("expected Insert mode, got %v", e.Mode)
	}

	// Type in Insert mode
	e.HandleInput('x')
	if e.Lines[0] != "xtest" {
		t.Errorf("expected xtest, got %s", e.Lines[0])
	}

	// Switch back to Normal (simulated Esc is handled in Screen, but engine can be set)
	e.Mode = ModeNormal
	e.HandleInput('h') // Move cursor back to 'x'
	e.HandleInput('x') // Delete char 'x'
	if e.Lines[0] != "test" {
		t.Errorf("expected test, got %s", e.Lines[0])
	}
}
