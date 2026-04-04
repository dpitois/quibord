package components

import (
	"strings"

	"github.com/charmbracelet/lipgloss"
	"github.com/yourusername/quibord/quibord-go/internal/ui/styles"
)

type VimCheatsheet struct{}

func NewVimCheatsheet() *VimCheatsheet {
	return &VimCheatsheet{}
}

func (c *VimCheatsheet) View() string {
	sections := []struct {
		title string
		cmds  []string
	}{
		{"Navigation", []string{"h,j,k,l: Move", "w,b: Word", "0,$: Line", "gg,G: File"}},
		{"Editing", []string{"i,a: Insert", "o: New Line", "x: Delete", "dd: Del Line"}},
		{"Advanced", []string{"u: Undo", "Ctrl+r: Redo", "/: Search", ":: Command"}},
	}

	var sb strings.Builder
	for _, s := range sections {
		sb.WriteString(lipgloss.NewStyle().Foreground(styles.AccentColor).Bold(true).Render(s.title))
		sb.WriteString("\n")
		for _, cmd := range s.cmds {
			sb.WriteString(lipgloss.NewStyle().Foreground(styles.FGColor).Render(" " + cmd))
			sb.WriteString("\n")
		}
		sb.WriteString("\n")
	}

	return lipgloss.NewStyle().
		Border(lipgloss.RoundedBorder()).
		BorderForeground(styles.MutedColor).
		Padding(1, 2).
		Render(sb.String())
}
