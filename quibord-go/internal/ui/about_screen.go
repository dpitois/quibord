package ui

import (
	"fmt"
	"strings"

	tea "github.com/charmbracelet/bubbletea"
	"github.com/charmbracelet/lipgloss"
	"github.com/dpitois/quibord/quibord-go/internal/ui/styles"
)

type AboutScreenModel struct {
	width  int
	height int
}

func NewAboutScreen() *AboutScreenModel {
	return &AboutScreenModel{}
}

func (m *AboutScreenModel) Init() tea.Cmd {
	return nil
}

func (m *AboutScreenModel) Update(msg tea.Msg) (tea.Model, tea.Cmd) {
	switch msg := msg.(type) {
	case tea.WindowSizeMsg:
		m.width = msg.Width
		m.height = msg.Height
	}
	return m, nil
}

func (m *AboutScreenModel) View() string {
	var s strings.Builder

	s.WriteString(styles.HeaderStyle.Render("About Quibord"))
	s.WriteString("\n\n")

	s.WriteString("Quibord is a terminal tool to help developers\n")
	s.WriteString("transition from AZERTY to QWERTY while learning Vim.\n\n")

	s.WriteString(fmt.Sprintf("%s 1.0.0 (Go Edition)\n", lipgloss.NewStyle().Foreground(styles.AccentColor).Render("Version:")))
	s.WriteString(fmt.Sprintf("%s dpitois\n", lipgloss.NewStyle().Foreground(styles.AccentColor).Render("Author:")))
	s.WriteString(fmt.Sprintf("%s MIT\n\n", lipgloss.NewStyle().Foreground(styles.AccentColor).Render("License:")))

	s.WriteString(lipgloss.NewStyle().Foreground(styles.MutedColor).Render("Built with Bubble Tea & Lipgloss"))
	s.WriteString("\n\n")
	s.WriteString(styles.HelpStyle.Render("[Esc] Back to Menu"))

	main := styles.MainContainer.Render(s.String())
	return lipgloss.Place(m.width, m.height, lipgloss.Center, lipgloss.Center, main)
}
