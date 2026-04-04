package ui

import (
	tea "github.com/charmbracelet/bubbletea"
	"github.com/yourusername/quibord/quibord-go/internal/models"
)

type Screen int

const (
	DashboardScreen Screen = iota
	QwertyScreen
	VimScreen
	StatsScreen
	ConfigScreen
	AboutScreen
)

type MainModel struct {
	CurrentScreen Screen
	Config        *models.Config
	Progress      *models.UserProgress
	
	Dashboard    *Dashboard
	Qwerty       *QwertyScreenModel
	Vim          *VimScreenModel
	Stats        *StatsScreenModel
	
	Width  int
	Height int
}

func NewMainModel(cfg *models.Config, progress *models.UserProgress) *MainModel {
	m := &MainModel{
		CurrentScreen: DashboardScreen,
		Config:        cfg,
		Progress:      progress,
	}
	m.Dashboard = NewDashboard()
	m.Stats = NewStatsScreen(progress)
	
	// Default lesson for now
	defaultLesson := &models.Lesson{
		Level: 1,
		Title: "Home Row",
		Exercises: []models.Exercise{
			{Content: "asdf asdf asdf jkl; jkl;"},
		},
	}
	m.Qwerty = NewQwertyScreen(defaultLesson)
	m.Vim = NewVimScreen(defaultLesson)

	return m
}

func (m *MainModel) Init() tea.Cmd {
	return nil
}

func (m *MainModel) Update(msg tea.Msg) (tea.Model, tea.Cmd) {
	var cmd tea.Cmd
	switch msg := msg.(type) {
	case tea.KeyMsg:
		switch msg.String() {
		case "ctrl+c":
			return m, tea.Quit
		case "q":
			if m.CurrentScreen == DashboardScreen {
				return m, tea.Quit
			}
		case "esc":
			if m.CurrentScreen != DashboardScreen {
				m.CurrentScreen = DashboardScreen
				return m, nil
			}
		}

	case tea.WindowSizeMsg:
		m.Width = msg.Width
		m.Height = msg.Height
	}

	// Route Update to current screen
	switch m.CurrentScreen {
	case DashboardScreen:
		var d tea.Model
		d, cmd = m.Dashboard.Update(msg)
		m.Dashboard = d.(*Dashboard)
		
		// Handle screen transitions from dashboard
		if m.Dashboard.selectedChoice != "" {
			switch m.Dashboard.selectedChoice {
			case "QWERTY Training":
				m.CurrentScreen = QwertyScreen
			case "Vim Introduction":
				m.CurrentScreen = VimScreen
			case "Statistics":
				m.CurrentScreen = StatsScreen
			case "Quit":
				return m, tea.Quit
			}
			m.Dashboard.selectedChoice = ""
		}

	case QwertyScreen:
		var q tea.Model
		q, cmd = m.Qwerty.Update(msg)
		m.Qwerty = q.(*QwertyScreenModel)
	case VimScreen:
		var v tea.Model
		v, cmd = m.Vim.Update(msg)
		m.Vim = v.(*VimScreenModel)
	case StatsScreen:
		var s tea.Model
		s, cmd = m.Stats.Update(msg)
		m.Stats = s.(*StatsScreenModel)
	}

	return m, cmd
}

func (m *MainModel) View() string {
	switch m.CurrentScreen {
	case DashboardScreen:
		return m.Dashboard.View()
	case QwertyScreen:
		return m.Qwerty.View()
	case VimScreen:
		return m.Vim.View()
	case StatsScreen:
		return m.Stats.View()
	default:
		return "Screen not implemented yet..."
	}
}
