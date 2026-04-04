package main

import (
	"fmt"
	"os"

	tea "github.com/charmbracelet/bubbletea"
	"github.com/yourusername/quibord/quibord-go/internal/models"
	"github.com/yourusername/quibord/quibord-go/internal/ui"
)

func main() {
	// Simple config fallback for now
	cfg := &models.Config{
		General: models.GeneralConfig{
			Theme: "dracula",
		},
	}

	// Initialize UI
	m := ui.NewMainModel(cfg)
	m.Dashboard = ui.NewDashboard()

	p := tea.NewProgram(m, tea.WithAltScreen())
	if _, err := p.Run(); err != nil {
		fmt.Printf("Alas, there's been an error: %v", err)
		os.Exit(1)
	}
}
