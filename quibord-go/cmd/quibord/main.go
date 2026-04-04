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
	// Base directories
	lessonDir := "../lessons"
	configDir := "./data" // Local to quibord-go

	// Fallback if running from root
	if _, err := os.Stat("lessons"); err == nil {
		lessonDir = "lessons"
		configDir = "quibord-go/data"
	}

	// Load Config
	cfg, err := data.LoadConfig(filepath.Join(configDir, "config/config.toml"))
	if err != nil {
		// Fallback default config
		cfg = &models.Config{
			General: models.GeneralConfig{Theme: "dracula"},
		}
	}

	// Load Progress
	statsMgr := data.NewStatsManager(configDir)
	progress, err := statsMgr.LoadProgress()
	if err != nil {
		progress = &models.UserProgress{}
	}

	// Lesson Manager
	lessonMgr := data.NewLessonManager(lessonDir)

	// Initialize UI
	m := ui.NewMainModel(cfg, progress, lessonMgr, statsMgr)

	p := tea.NewProgram(m, tea.WithAltScreen())
	if _, err := p.Run(); err != nil {
		fmt.Printf("Alas, there's been an error: %v", err)
		os.Exit(1)
	}
}
