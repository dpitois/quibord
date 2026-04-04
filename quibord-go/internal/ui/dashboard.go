package ui

import (
	"fmt"
	"strings"

	tea "github.com/charmbracelet/bubbletea"
	"github.com/charmbracelet/lipgloss"
	"github.com/yourusername/quibord/quibord-go/internal/ui/styles"
)

type Dashboard struct {
	cursor         int
	choices        []string
	selectedChoice string
	width          int
	height         int
}

func NewDashboard() *Dashboard {
	return &Dashboard{
		choices: []string{
			"QWERTY Training",
			"Vim Introduction",
			"Combined Mode",
			"Free Practice",
			"Statistics",
			"Configuration",
			"About",
			"Quit",
		},
	}
}

func (d *Dashboard) Init() tea.Cmd {
	return nil
}

func (d *Dashboard) Update(msg tea.Msg) (tea.Model, tea.Cmd) {
	switch msg := msg.(type) {
	case tea.KeyMsg:
		switch msg.String() {
		case "up", "k":
			if d.cursor > 0 {
				d.cursor--
			}
		case "down", "j":
			if d.cursor < len(d.choices)-1 {
				d.cursor++
			}
		case "enter":
			d.selectedChoice = d.choices[d.cursor]
			if d.selectedChoice == "Quit" {
				return d, tea.Quit
			}
		}
	case tea.WindowSizeMsg:
		d.width = msg.Width
		d.height = msg.Height
	}
	return d, nil
}

func (d *Dashboard) View() string {
	var s strings.Builder

	s.WriteString(styles.HeaderStyle.Render("Quibord (Go Edition)"))
	s.WriteString("\n\n")

	for i, choice := range d.choices {
		cursor := "  "
		style := lipgloss.NewStyle().PaddingLeft(2)
		if d.cursor == i {
			cursor = lipgloss.NewStyle().Foreground(styles.AccentColor).Render("󰜴 ")
			style = style.Foreground(styles.AccentColor).Bold(true)
		}
		s.WriteString(fmt.Sprintf("%s %s\n", cursor, style.Render(choice)))
	}

	s.WriteString("\n")
	s.WriteString(styles.HelpStyle.Render("[↑/↓/j/k] Navigate  [Enter] Select  [q] Quit"))

	main := styles.MainContainer.Render(s.String())
	
	// Centering (approximate)
	return lipgloss.Place(d.width, d.height, lipgloss.Center, lipgloss.Center, main)
}
