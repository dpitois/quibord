package components

import (
	"fmt"
	"strings"

	"github.com/charmbracelet/lipgloss"
	"github.com/yourusername/quibord/quibord-go/internal/ui/styles"
)

type Keyboard struct {
	HighlightKey rune
	ShowAzerty   bool
}

func NewKeyboard() *Keyboard {
	return &Keyboard{}
}

func (k *Keyboard) View() string {
	rows := [][]string{
		{"`", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "=", "Back"},
		{"Tab", "Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P", "[", "]", "\\"},
		{"Caps", "A", "S", "D", "F", "G", "H", "J", "K", "L", ";", "'", "Enter"},
		{"Shift", "Z", "X", "C", "V", "B", "N", "M", ",", ".", "/", "Shift"},
		{"Space"},
	}

	var sb strings.Builder

	for _, row := range rows {
		var keys []string
		for _, key := range row {
			keys = append(keys, k.renderKey(key))
		}
		sb.WriteString(lipgloss.JoinHorizontal(lipgloss.Top, keys...))
		sb.WriteString("\n")
	}

	return lipgloss.NewStyle().
		Border(lipgloss.RoundedBorder()).
		BorderForeground(styles.MutedColor).
		Padding(1, 2).
		Render(sb.String())
}

func (k *Keyboard) renderKey(key string) string {
	style := lipgloss.NewStyle().
		Border(lipgloss.NormalBorder()).
		BorderForeground(styles.MutedColor).
		Padding(0, 1).
		Foreground(styles.FGColor).
		Width(3)

	if len(key) > 1 {
		style = style.Width(6)
	}

	if key == "Space" {
		style = style.Width(30)
	}

	// Highlight check
	if len(key) == 1 && strings.ToUpper(string(k.HighlightKey)) == strings.ToUpper(key) {
		style = style.BorderForeground(styles.AccentColor).
			Foreground(styles.AccentColor).
			Bold(true)
	} else if k.HighlightKey == ' ' && key == "Space" {
		style = style.BorderForeground(styles.AccentColor).
			Foreground(styles.AccentColor).
			Bold(true)
	}

	return style.Render(fmt.Sprintf("%s", key))
}
