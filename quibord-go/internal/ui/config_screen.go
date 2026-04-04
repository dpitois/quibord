package ui

import (
	"fmt"
	"strings"

	tea "github.com/charmbracelet/bubbletea"
	"github.com/charmbracelet/lipgloss"
	"github.com/dpitois/quibord/quibord-go/internal/models"
	"github.com/dpitois/quibord/quibord-go/internal/ui/styles"
)

type ConfigScreenModel struct {
	config *models.Config
	width  int
	height int
}

func NewConfigScreen(cfg *models.Config) *ConfigScreenModel {
	return &ConfigScreenModel{config: cfg}
}

func (m *ConfigScreenModel) Init() tea.Cmd {
	return nil
}

func (m *ConfigScreenModel) Update(msg tea.Msg) (tea.Model, tea.Cmd) {
	switch msg := msg.(type) {
	case tea.WindowSizeMsg:
		m.width = msg.Width
		m.height = msg.Height
	}
	return m, nil
}

func (m *ConfigScreenModel) View() string {
	var s strings.Builder

	s.WriteString(styles.HeaderStyle.Render("Configuration"))
	s.WriteString("\n\n")

	s.WriteString(lipgloss.NewStyle().Foreground(styles.AccentColor).Bold(true).Render("General\n"))
	s.WriteString(fmt.Sprintf(" Theme: %s\n", m.config.General.Theme))
	s.WriteString(fmt.Sprintf(" Keyboard Visible: %v\n", m.config.General.ShowKeyboard))
	s.WriteString(fmt.Sprintf(" Sound Enabled: %v\n\n", m.config.General.SoundEnabled))

	s.WriteString(lipgloss.NewStyle().Foreground(styles.AccentColor).Bold(true).Render("QWERTY\n"))
	s.WriteString(fmt.Sprintf(" Target WPM: %d\n", m.config.Qwerty.TargetWPM))
	s.WriteString(fmt.Sprintf(" Min Accuracy: %.1f%%\n\n", m.config.Qwerty.MinAccuracy))

	s.WriteString(lipgloss.NewStyle().Foreground(styles.AccentColor).Bold(true).Render("Vim\n"))
	s.WriteString(fmt.Sprintf(" Strict Mode: %v\n", m.config.Vim.StrictMode))
	s.WriteString(fmt.Sprintf(" Show Cheatsheet: %v\n\n", m.config.Vim.ShowCheatsheet))

	s.WriteString(lipgloss.NewStyle().Foreground(styles.MutedColor).Render("(Editing configuration is not yet supported in Go version)"))
	s.WriteString("\n\n")
	s.WriteString(styles.HelpStyle.Render("[Esc] Back to Menu"))

	main := styles.MainContainer.Render(s.String())
	return lipgloss.Place(m.width, m.height, lipgloss.Center, lipgloss.Center, main)
}
