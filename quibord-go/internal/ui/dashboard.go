package ui

import (
	"fmt"
	"strings"

	tea "github.com/charmbracelet/bubbletea"
	"github.com/charmbracelet/lipgloss"
	"github.com/dpitois/quibord/quibord-go/internal/ui/styles"
)

type menuChoice struct {
	label   string
	enabled bool
}

type Dashboard struct {
	cursor         int
	choices        []menuChoice
	selectedChoice string
	width          int
	height         int
}

func NewDashboard() *Dashboard {
	return &Dashboard{
		choices: []menuChoice{
			{"QWERTY Training", true},
			{"Vim Introduction", true},
			{"Combined Mode", false},
			{"Free Practice", false},
			{"Statistics", true},
			{"Configuration", true},
			{"About", true},
			{"Quit", true},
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
			d.moveCursor(-1)
		case "down", "j":
			d.moveCursor(1)
		case "enter":
			if d.choices[d.cursor].enabled {
				d.selectedChoice = d.choices[d.cursor].label
				if d.selectedChoice == "Quit" {
					return d, tea.Quit
				}
			}
		}
	case tea.WindowSizeMsg:
		d.width = msg.Width
		d.height = msg.Height
	}
	return d, nil
}

func (d *Dashboard) moveCursor(delta int) {
	newCursor := d.cursor
	for {
		newCursor += delta
		if newCursor < 0 {
			newCursor = len(d.choices) - 1
		} else if newCursor >= len(d.choices) {
			newCursor = 0
		}

		if d.choices[newCursor].enabled {
			d.cursor = newCursor
			break
		}
		
		// Safety check to avoid infinite loop if all are disabled
		if newCursor == d.cursor {
			break
		}
	}
}

func (d *Dashboard) View() string {
	var s strings.Builder

	s.WriteString(styles.HeaderStyle.Render("Quibord (Go Edition)"))
	s.WriteString("\n\n")

	for i, choice := range d.choices {
		cursor := "  "
		style := lipgloss.NewStyle().PaddingLeft(2)
		
		if !choice.enabled {
			style = style.Foreground(styles.MutedColor).Strikethrough(false)
			s.WriteString(fmt.Sprintf("%s %s %s\n", cursor, style.Render(choice.label), styles.HelpStyle.Render("(Soon)")))
			continue
		}

		if d.cursor == i {
			cursor = lipgloss.NewStyle().Foreground(styles.AccentColor).Render("󰜴 ")
			style = style.Foreground(styles.AccentColor).Bold(true)
		}
		
		s.WriteString(fmt.Sprintf("%s %s\n", cursor, style.Render(choice.label)))
	}

	s.WriteString("\n")
	s.WriteString(styles.HelpStyle.Render("[↑/↓/j/k] Navigate  [Enter] Select  [q] Quit"))

	main := styles.MainContainer.Render(s.String())
	return lipgloss.Place(d.width, d.height, lipgloss.Center, lipgloss.Center, main)
}
