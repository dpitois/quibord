package main

import (
	"fmt"
	"os"
	"path/filepath"

	tea "github.com/charmbracelet/bubbletea"
	"github.com/dpitois/quibord/quibord-go/internal/data"
	"github.com/dpitois/quibord/quibord-go/internal/models"
	"github.com/dpitois/quibord/quibord-go/internal/ui"
)

func main() {
	// Base directory for data (adjust as needed)
	baseDir := "."
	if _, err := os.Stat("../quibord-rs/data"); err == nil {
		baseDir = "../quibord-rs/data"
	}

	// Load Config
	cfg, err := data.LoadConfig(filepath.Join(baseDir, "config.toml"))
	if err != nil {
		// Fallback default config
		cfg = &models.Config{
			General: models.GeneralConfig{Theme: "dracula"},
		}
	}

	// Load Progress
	statsMgr := data.NewStatsManager(baseDir)
	progress, err := statsMgr.LoadProgress()
	if err != nil {
		progress = &models.UserProgress{}
	}

	// Lesson Manager
	lessonMgr := data.NewLessonManager(baseDir)

	// Initialize UI
	m := ui.NewMainModel(cfg, progress, lessonMgr)

	p := tea.NewProgram(m, tea.WithAltScreen())
	if _, err := p.Run(); err != nil {
		fmt.Printf("Alas, there's been an error: %v", err)
		os.Exit(1)
	}
}
