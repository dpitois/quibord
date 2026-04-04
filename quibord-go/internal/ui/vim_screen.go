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

type VimScreenModel struct {
	lesson     *models.Lesson
	engine     *engine.VimEngine
	cheatsheet *components.VimCheatsheet
	width      int
	height     int
}

func NewVimScreen(lesson *models.Lesson) *VimScreenModel {
	content := ""
	if len(lesson.Exercises) > 0 {
		content = lesson.Exercises[0].Content
	}
	return &VimScreenModel{
		lesson:     lesson,
		engine:     engine.NewVimEngine(content),
		cheatsheet: components.NewVimCheatsheet(),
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
				// TODO: Back to dashboard
			}
		case "backspace":
			if m.engine.Mode == engine.ModeInsert {
				// Handle backspace in insert mode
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

	// Header
	s.WriteString(styles.HeaderStyle.Render(fmt.Sprintf("Vim Lesson: %s", m.lesson.Title)))
	s.WriteString("\n\n")

	// Editor Area
	editor := m.renderEditor()
	
	// Layout: Editor + Cheatsheet
	content := lipgloss.JoinHorizontal(lipgloss.Top, editor, m.cheatsheet.View())
	s.WriteString(content)
	s.WriteString("\n\n")

	// Status line
	status := m.renderStatusLine()
	s.WriteString(status)

	main := styles.MainContainer.Render(s.String())
	return lipgloss.Place(m.width, m.height, lipgloss.Center, lipgloss.Center, main)
}

func (m *VimScreenModel) renderEditor() string {
	var sb strings.Builder
	for r, line := range m.engine.Lines {
		sb.WriteString(fmt.Sprintf("%2d │ ", r+1))
		
		runes := []rune(line)
		for c, char := range runes {
			if r == m.engine.CursorRow && c == m.engine.CursorCol {
				// Render cursor
				style := lipgloss.NewStyle().Background(styles.AccentColor).Foreground(styles.BGColor)
				sb.WriteString(style.Render(string(char)))
			} else {
				sb.WriteString(string(char))
			}
		}
		
		// Handle cursor at the end of line
		if r == m.engine.CursorRow && m.engine.CursorCol == len(runes) {
			sb.WriteString(lipgloss.NewStyle().Background(styles.AccentColor).Render(" "))
		}
		
		sb.WriteString("\n")
	}

	return lipgloss.NewStyle().
		Width(50).
		Height(15).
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
	cmd := ""
	if m.engine.Mode == engine.ModeCommand {
		cmd = " :" + m.engine.CommandBuffer
	}

	return lipgloss.JoinHorizontal(lipgloss.Left,
		modeStyle.Render(modeStr),
		lipgloss.NewStyle().Background(styles.MutedColor).Render(pos),
		cmd,
	)
}
