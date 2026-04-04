package ui

import (
	"fmt"
	"strings"

	tea "github.com/charmbracelet/bubbletea"
	"github.com/charmbracelet/lipgloss"
	"github.com/dpitois/quibord/quibord-go/internal/engine"
	"github.com/dpitois/quibord/quibord-go/internal/models"
	"github.com/dpitois/quibord/quibord-go/internal/ui/components"
	"github.com/dpitois/quibord/quibord-go/internal/ui/styles"
)

type QwertyScreenModel struct {
	lesson                *models.Lesson
	currentExerciseIndex  int
	engine                *engine.QwertyEngine
	keyboard              *components.Keyboard
	isLessonComplete      bool
	width                 int
	height                int
}

func NewQwertyScreen(lesson *models.Lesson) *QwertyScreenModel {
	m := &QwertyScreenModel{
		lesson:   lesson,
		keyboard: components.NewKeyboard(),
	}
	m.loadExercise(0)
	return m
}

func (m *QwertyScreenModel) loadExercise(index int) {
	if index >= len(m.lesson.Exercises) {
		m.isLessonComplete = true
		return
	}
	m.currentExerciseIndex = index
	m.engine = engine.NewQwertyEngine(m.lesson.Exercises[index].Content)
	m.engine.Start()
}

func (m *QwertyScreenModel) Init() tea.Cmd {
	return nil
}

func (m *QwertyScreenModel) Update(msg tea.Msg) (tea.Model, tea.Cmd) {
	switch msg := msg.(type) {
	case tea.KeyMsg:
		switch msg.String() {
		case "esc":
			return m, func() tea.Msg { return BackToDashboardMsg{} }
		case "backspace":
			if !m.engine.IsFinished {
				m.engine.HandleBackspace()
			}
		case "enter":
			if m.isLessonComplete {
				return m, func() tea.Msg { return BackToDashboardMsg{} }
			}
			if m.engine.IsFinished {
				m.loadExercise(m.currentExerciseIndex + 1)
			}
		default:
			if !m.engine.IsFinished && len(msg.Runes) > 0 {
				m.engine.HandleInput(msg.Runes[0])
			}
		}

	case tea.WindowSizeMsg:
		m.width = msg.Width
		m.height = msg.Height
	}

	// Update keyboard highlight
	if !m.isLessonComplete && !m.engine.IsFinished {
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

	if m.isLessonComplete {
		return m.renderSummary()
	}

	// Header
	s.WriteString(styles.HeaderStyle.Render(fmt.Sprintf("Level %d: %s", m.lesson.Level, m.lesson.Title)))
	s.WriteString("\n")
	s.WriteString(lipgloss.NewStyle().Foreground(styles.MutedColor).Render(fmt.Sprintf("Exercise %d/%d", m.currentExerciseIndex+1, len(m.lesson.Exercises))))
	s.WriteString("\n\n")

	// Stats Row
	stats := fmt.Sprintf("WPM: %.1f | Accuracy: %.1f%% | Progress: %.0f%%",
		m.engine.GetWPM(), m.engine.GetAccuracy(), m.engine.GetProgress()*100)
	s.WriteString(lipgloss.NewStyle().Foreground(styles.MutedColor).Render(stats))
	s.WriteString("\n\n")

	// Text Display
	s.WriteString(m.renderTextDisplay())
	s.WriteString("\n\n")

	// Feedback / Instructions
	if m.engine.IsFinished {
		s.WriteString(lipgloss.NewStyle().Foreground(styles.SuccessColor).Bold(true).Render("✓ Exercise Complete!"))
		s.WriteString("\n")
		s.WriteString(lipgloss.NewStyle().Foreground(styles.AccentColor).Render("Press [Enter] for next exercise"))
	} else {
		s.WriteString(m.keyboard.View())
	}
	s.WriteString("\n\n")

	s.WriteString(styles.HelpStyle.Render("[Esc] Menu  [Backspace] Correct  [q] Quit"))

	main := styles.MainContainer.Render(s.String())
	return lipgloss.Place(m.width, m.height, lipgloss.Center, lipgloss.Center, main)
}

func (m *QwertyScreenModel) renderSummary() string {
	var s strings.Builder
	s.WriteString(styles.HeaderStyle.Render("Lesson Complete!"))
	s.WriteString("\n\n")
	s.WriteString(fmt.Sprintf("You've finished %s\n\n", m.lesson.Title))
	
	s.WriteString(lipgloss.NewStyle().Foreground(styles.AccentColor).Render("Great job!"))
	s.WriteString("\n\n")
	s.WriteString(styles.HelpStyle.Render("Press [Enter] to return to Dashboard"))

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
			if i == len([]rune(m.engine.InputText)) && !m.engine.IsFinished {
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
