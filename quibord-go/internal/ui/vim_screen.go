package ui

import (
	"fmt"
	"strings"
	"time"

	tea "github.com/charmbracelet/bubbletea"
	"github.com/charmbracelet/lipgloss"
	"github.com/dpitois/quibord/quibord-go/internal/engine"
	"github.com/dpitois/quibord/quibord-go/internal/models"
	"github.com/dpitois/quibord/quibord-go/internal/ui/components"
	"github.com/dpitois/quibord/quibord-go/internal/ui/styles"
)

type VimScreenModel struct {
	lesson               *models.Lesson
	currentExerciseIndex int
	engine               *engine.VimEngine
	cheatsheet           *components.VimCheatsheet
	isLessonComplete     bool
	
	// Stats
	startTime            time.Time
	
	width                int
	height               int
}

func NewVimScreen(lesson *models.Lesson) *VimScreenModel {
	m := &VimScreenModel{
		lesson:     lesson,
		cheatsheet: components.NewVimCheatsheet(),
		startTime:  time.Now(),
	}
	m.loadExercise(0)
	return m
}


func (m *VimScreenModel) loadExercise(index int) {
	if index >= len(m.lesson.Exercises) {
		m.isLessonComplete = true
		return
	}
	m.currentExerciseIndex = index
	m.engine = engine.NewVimEngine(&m.lesson.Exercises[index])
}

func (m *VimScreenModel) buildSession() *models.Session {
	duration := time.Since(m.startTime)
	return &models.Session{
		Date:               time.Now(),
		DurationSeconds:    int(duration.Seconds()),
		LessonID:           m.lesson.ID,
		ExercisesCompleted: m.currentExerciseIndex,
	}
}

func (m *VimScreenModel) Init() tea.Cmd {
	return nil
}

func (m *VimScreenModel) Update(msg tea.Msg) (tea.Model, tea.Cmd) {
	switch msg := msg.(type) {
	case tea.KeyMsg:
		switch msg.String() {
		case "esc":
			if m.engine.Mode == engine.ModeInsert {
				m.engine.Mode = engine.ModeNormal
			} else {
				return m, func() tea.Msg { return BackToDashboardMsg{Session: m.buildSession()} }
			}
		case "enter":
			if m.isLessonComplete {
				return m, func() tea.Msg { return BackToDashboardMsg{Session: m.buildSession()} }
			}
			if m.engine.IsFinished() {
				m.loadExercise(m.currentExerciseIndex + 1)
			} else if m.engine.Mode == engine.ModeInsert {
				m.engine.HandleInput('\n')
			}
		case "backspace":
			if m.engine.Mode == engine.ModeInsert {
				rowRunes := []rune(m.engine.Lines[m.engine.CursorRow])
				if m.engine.CursorCol > 0 {
					m.engine.Lines[m.engine.CursorRow] = string(append(rowRunes[:m.engine.CursorCol-1], rowRunes[m.engine.CursorCol:]...))
					m.engine.CursorCol--
				}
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
	return m, nil
}

func (m *VimScreenModel) View() string {
	var s strings.Builder

	if m.isLessonComplete {
		return m.renderSummary()
	}

	// Header
	s.WriteString(styles.HeaderStyle.Render(fmt.Sprintf("Vim: %s", m.lesson.Title)))
	s.WriteString("\n")
	s.WriteString(lipgloss.NewStyle().Foreground(styles.MutedColor).Render(fmt.Sprintf("Exercise %d/%d", m.currentExerciseIndex+1, len(m.lesson.Exercises))))
	s.WriteString("\n\n")

	// Task / Instructions
	taskText := m.engine.Exercise.Task
	if taskText == "" {
		taskText = m.engine.Exercise.Hint
	}
	taskBox := lipgloss.NewStyle().
		Foreground(styles.AccentColor).
		Padding(0, 1).
		Border(lipgloss.DoubleBorder(), false, false, false, true).
		BorderForeground(styles.AccentColor).
		Render(fmt.Sprintf("GOAL: %s", taskText))
	
	s.WriteString(taskBox)
	s.WriteString("\n\n")

	// Editor Area + Cheatsheet
	editor := m.renderEditor()
	content := lipgloss.JoinHorizontal(lipgloss.Top, editor, m.cheatsheet.View())
	s.WriteString(content)
	s.WriteString("\n\n")

	// Feedback
	if m.engine.IsFinished() {
		s.WriteString(lipgloss.NewStyle().Foreground(styles.SuccessColor).Bold(true).Render("✓ Goal Achieved!"))
		s.WriteString("\n")
		s.WriteString(lipgloss.NewStyle().Foreground(styles.AccentColor).Render("Press [Enter] for next exercise"))
	} else {
		s.WriteString(m.renderStatusLine())
	}

	main := styles.MainContainer.Render(s.String())
	return lipgloss.Place(m.width, m.height, lipgloss.Center, lipgloss.Center, main)
}

func (m *VimScreenModel) renderEditor() string {
	var sb strings.Builder
	for r, line := range m.engine.Lines {
		sb.WriteString(fmt.Sprintf("%2d │ ", r+1))
		
		runes := []rune(line)
		// Potential target highlight
		targetCol := -1
		if m.engine.Exercise.DisplayMode == models.VimNavigationMode && len(m.engine.Exercise.TargetLineCol) >= 2 {
			if r == m.engine.Exercise.TargetLineCol[0] {
				targetCol = m.engine.Exercise.TargetLineCol[1]
			}
		}

		// Loop up to max possible cursor pos
		maxC := len(runes)
		if m.engine.Mode != engine.ModeInsert && maxC > 0 {
			maxC--
		}

		for c := 0; c <= len(runes); c++ {
			if c >= len(runes) && (r != m.engine.CursorRow || c != m.engine.CursorCol) {
				continue
			}

			charStr := " "
			if c < len(runes) {
				charStr = string(runes[c])
			}

			style := lipgloss.NewStyle()
			
			// Highlight 'X' or target coordinates
			if (targetCol != -1 && c == targetCol) || charStr == "X" {
				style = style.Foreground(styles.BGColor).Background(styles.WarningColor).Bold(true)
			}

			// Render cursor
			if r == m.engine.CursorRow && c == m.engine.CursorCol {
				style = style.Background(styles.AccentColor).Foreground(styles.BGColor)
			}
			
			sb.WriteString(style.Render(charStr))
		}
		sb.WriteString("\n")
	}

	return lipgloss.NewStyle().
		Width(50).
		Height(12).
		Border(lipgloss.NormalBorder()).
		BorderForeground(styles.MutedColor).
		Padding(1).
		Render(sb.String())
}

func (m *VimScreenModel) renderStatusLine() string {
	modeStr := "NORMAL"
	modeStyle := lipgloss.NewStyle().Background(styles.AccentColor).Foreground(styles.BGColor).Padding(0, 1)
	
	switch m.engine.Mode {
	case engine.ModeInsert:
		modeStr = "INSERT"
		modeStyle = modeStyle.Background(styles.SuccessColor)
	case engine.ModeCommand:
		modeStr = "COMMAND"
		modeStyle = modeStyle.Background(styles.WarningColor)
	}

	pos := fmt.Sprintf(" %d:%d ", m.engine.CursorRow+1, m.engine.CursorCol+1)
	return lipgloss.JoinHorizontal(lipgloss.Left,
		modeStyle.Render(modeStr),
		lipgloss.NewStyle().Background(styles.MutedColor).Render(pos),
		" :"+m.engine.CommandBuffer,
	)
}

func (m *VimScreenModel) renderSummary() string {
	var s strings.Builder
	s.WriteString(styles.HeaderStyle.Render("Vim Training Complete!"))
	s.WriteString("\n\n")
	s.WriteString(fmt.Sprintf("You've finished %s\n\n", m.lesson.Title))
	s.WriteString(lipgloss.NewStyle().Foreground(styles.SuccessColor).Render("You're getting better at Vim!"))
	s.WriteString("\n\n")
	s.WriteString(styles.HelpStyle.Render("Press [Enter] to return to Dashboard"))

	main := styles.MainContainer.Render(s.String())
	return lipgloss.Place(m.width, m.height, lipgloss.Center, lipgloss.Center, main)
}
