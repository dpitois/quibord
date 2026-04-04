package ui

import (
	"fmt"
	"strings"

	tea "github.com/charmbracelet/bubbletea"
	"github.com/charmbracelet/lipgloss"
	"github.com/yourusername/quibord/quibord-go/internal/engine"
	"github.com/yourusername/quibord/quibord-go/internal/models"
	"github.com/yourusername/quibord/quibord-go/internal/ui/components"
	"github.com/yourusername/quibord/quibord-go/internal/ui/styles"
)

type QwertyScreenModel struct {
	lesson   *models.Lesson
	engine   *engine.QwertyEngine
	keyboard *components.Keyboard
	width    int
	height   int
}

func NewQwertyScreen(lesson *models.Lesson) *QwertyScreenModel {
	// Simple case: first exercise
	content := ""
	if len(lesson.Exercises) > 0 {
		content = lesson.Exercises[0].Content
	}

	return &QwertyScreenModel{
		lesson:   lesson,
		engine:   engine.NewQwertyEngine(content),
		keyboard: components.NewKeyboard(),
	}
}

func (m *QwertyScreenModel) Init() tea.Cmd {
	return nil
}

func (m *QwertyScreenModel) Update(msg tea.Msg) (tea.Model, tea.Cmd) {
	switch msg := msg.(type) {
	case tea.KeyMsg:
		switch msg.String() {
		case "esc":
			// TODO: Back to dashboard
			return m, nil
		case "backspace":
			m.engine.HandleBackspace()
		case "enter":
			if m.engine.IsFinished {
				// TODO: Next exercise or finish lesson
			}
		default:
			if len(msg.Runes) > 0 {
				m.engine.HandleInput(msg.Runes[0])
			}
		}

	case tea.WindowSizeMsg:
		m.width = msg.Width
		m.height = msg.Height
	}

	// Update keyboard highlight
	if !m.engine.IsFinished {
		targetRunes := []rune(m.engine.TargetText)
		currentIndex := len([]rune(m.engine.InputText))
		if currentIndex < len(targetRunes) {
			m.keyboard.HighlightKey = targetRunes[currentIndex]
		}
	}

	return m, nil
}

func (m *QwertyScreenModel) View() string {
	var s strings.Builder

	// Header
	s.WriteString(styles.HeaderStyle.Render(fmt.Sprintf("Level %d: %s", m.lesson.Level, m.lesson.Title)))
	s.WriteString("\n\n")

	// Stats Row
	stats := fmt.Sprintf("WPM: %.1f | Accuracy: %.1f%% | Progress: %.0f%%",
		m.engine.GetWPM(), m.engine.GetAccuracy(), m.engine.GetProgress()*100)
	s.WriteString(lipgloss.NewStyle().Foreground(styles.MutedColor).Render(stats))
	s.WriteString("\n\n")

	// Text Display
	s.WriteString(m.renderTextDisplay())
	s.WriteString("\n\n")

	// Keyboard
	s.WriteString(m.keyboard.View())
	s.WriteString("\n\n")

	s.WriteString(styles.HelpStyle.Render("[Esc] Menu  [Backspace] Correct  [q] Quit"))

	main := styles.MainContainer.Render(s.String())
	return lipgloss.Place(m.width, m.height, lipgloss.Center, lipgloss.Center, main)
}

func (m *QwertyScreenModel) renderTextDisplay() string {
	target := []rune(m.engine.TargetText)
	var sb strings.Builder

	for i, char := range target {
		state := m.engine.GetCharState(i)
		charStr := string(char)
		if char == '\n' {
			charStr = "↵\n"
		}

		style := lipgloss.NewStyle()
		switch state {
		case engine.StateCorrect:
			style = style.Foreground(styles.SuccessColor)
		case engine.StateError:
			style = style.Foreground(styles.BGColor).Background(styles.ErrorColor)
		case engine.StateNone:
			if i == len([]rune(m.engine.InputText)) {
				style = style.Underline(true).Bold(true).Foreground(styles.AccentColor)
			} else {
				style = style.Foreground(styles.MutedColor)
			}
		}
		sb.WriteString(style.Render(charStr))
	}

	return lipgloss.NewStyle().
		Padding(1, 2).
		Border(lipgloss.NormalBorder()).
		BorderForeground(styles.MutedColor).
		Width(60).
		Render(sb.String())
}
