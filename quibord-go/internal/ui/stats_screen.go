package ui

import (
	"fmt"
	"strings"

	tea "github.com/charmbracelet/bubbletea"
	"github.com/charmbracelet/lipgloss"
	"github.com/yourusername/quibord/quibord-go/internal/models"
	"github.com/yourusername/quibord/quibord-go/internal/ui/styles"
)

type StatsScreenModel struct {
	progress *models.UserProgress
	width    int
	height   int
}

func NewStatsScreen(progress *models.UserProgress) *StatsScreenModel {
	return &StatsScreenModel{
		progress: progress,
	}
}

func (m *StatsScreenModel) Init() tea.Cmd {
	return nil
}

func (m *StatsScreenModel) Update(msg tea.Msg) (tea.Model, tea.Cmd) {
	switch msg := msg.(type) {
	case tea.KeyMsg:
		if msg.String() == "esc" || msg.String() == "q" {
			// Return to dashboard
		}
	case tea.WindowSizeMsg:
		m.width = msg.Width
		m.height = msg.Height
	}
	return m, nil
}

func (m *StatsScreenModel) View() string {
	var s strings.Builder

	s.WriteString(styles.HeaderStyle.Render("Your Statistics"))
	s.WriteString("\n\n")

	gs := m.progress.GlobalStats
	
	s.WriteString(fmt.Sprintf("Total Sessions: %d\n", gs.TotalSessions))
	s.WriteString(fmt.Sprintf("Total Time: %d mins\n", gs.TotalTimeMinutes))
	s.WriteString("\n")
	
	s.WriteString(lipgloss.NewStyle().Foreground(styles.AccentColor).Render("QWERTY Stats\n"))
	s.WriteString(fmt.Sprintf(" Best WPM: %.1f\n", gs.QwertyWPMBest))
	s.WriteString(fmt.Sprintf(" Accuracy: %.1f%%\n", gs.AccuracyBest))
	s.WriteString("\n")

	s.WriteString(lipgloss.NewStyle().Foreground(styles.AccentColor).Render("Problematic Keys\n"))
	if len(gs.ProblematicKeys) == 0 {
		s.WriteString(" None yet! Keep practicing.\n")
	} else {
		for key, count := range gs.ProblematicKeys {
			s.WriteString(fmt.Sprintf(" %s: %d errors\n", key, count))
		}
	}

	s.WriteString("\n")
	s.WriteString(styles.HelpStyle.Render("[Esc] Back"))

	main := styles.MainContainer.Render(s.String())
	return lipgloss.Place(m.width, m.height, lipgloss.Center, lipgloss.Center, main)
}
