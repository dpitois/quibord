package styles

import "github.com/charmbracelet/lipgloss"

var (
	// Basic Colors
	AccentColor  = lipgloss.Color("#7aa2f7")
	SuccessColor = lipgloss.Color("#9ece6a")
	ErrorColor   = lipgloss.Color("#f7768e")
	WarningColor = lipgloss.Color("#e0af68")
	MutedColor   = lipgloss.Color("#565f89")
	FGColor      = lipgloss.Color("#c0caf5")
	BGColor      = lipgloss.Color("#1a1b26")

	// Components
	HeaderStyle = lipgloss.NewStyle().
			Foreground(AccentColor).
			Bold(true).
			Padding(0, 1)

	TitleStyle = lipgloss.NewStyle().
			Foreground(AccentColor).
			Bold(true).
			MarginLeft(2)

	ItemStyle = lipgloss.NewStyle().
			PaddingLeft(4)

	SelectedItemStyle = lipgloss.NewStyle().
				PaddingLeft(2).
				Foreground(AccentColor).
				Render("󰜴 ") // Using a nerd font arrow or simple text

	HelpStyle = lipgloss.NewStyle().
			Foreground(MutedColor)

	MainContainer = lipgloss.NewStyle().
			Border(lipgloss.RoundedBorder()).
			BorderForeground(AccentColor).
			Padding(1, 2)
)

func SelectionMarker(selected bool) string {
	if selected {
		return lipgloss.NewStyle().Foreground(AccentColor).Render("󰜴 ")
	}
	return "  "
}
