package ui

import (
	tea "github.com/charmbracelet/bubbletea"
	"github.com/dpitois/quibord/quibord-go/internal/data"
	"github.com/dpitois/quibord/quibord-go/internal/models"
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

// Message sent when a screen wants to return to the dashboard
type BackToDashboardMsg struct {
	Session *models.Session
}

type MainModel struct {
	CurrentScreen Screen
	Config        *models.Config
	Progress      *models.UserProgress
	LessonMgr     *data.LessonManager
	StatsMgr      *data.StatsManager
	
	Dashboard *Dashboard
	Qwerty    *QwertyScreenModel
	Vim       *VimScreenModel
	Stats     *StatsScreenModel
	About     *AboutScreenModel
	ConfigScr *ConfigScreenModel
	
	Width  int
	Height int
}

func NewMainModel(cfg *models.Config, progress *models.UserProgress, lm *data.LessonManager, sm *data.StatsManager) *MainModel {
	m := &MainModel{
		CurrentScreen: DashboardScreen,
		Config:        cfg,
		Progress:      progress,
		LessonMgr:     lm,
		StatsMgr:      sm,
	}
	m.Dashboard = NewDashboard()
	m.Stats = NewStatsScreen(progress)
	m.About = NewAboutScreen()
	m.ConfigScr = NewConfigScreen(cfg)
	
	return m
}


func (m *MainModel) Init() tea.Cmd {
	return nil
}

func (m *MainModel) Update(msg tea.Msg) (tea.Model, tea.Cmd) {
	var cmd tea.Cmd
	
	// Handle window resizing for ALL models
	if msg, ok := msg.(tea.WindowSizeMsg); ok {
		m.Width = msg.Width
		m.Height = msg.Height
		
		m.Dashboard.Update(msg)
		if m.Qwerty != nil { m.Qwerty.Update(msg) }
		if m.Vim != nil { m.Vim.Update(msg) }
		m.Stats.Update(msg)
		m.About.Update(msg)
		m.ConfigScr.Update(msg)
	}

	switch msg := msg.(type) {
	case BackToDashboardMsg:
		if msg.Session != nil {
			m.Progress.AddSession(*msg.Session)
			m.StatsMgr.SaveProgress(m.Progress)
			// Refresh stats screen with new data
			m.Stats = NewStatsScreen(m.Progress)
		}
		m.CurrentScreen = DashboardScreen
		return m, nil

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
				// Load real lesson 1
				lesson, err := m.LessonMgr.LoadLesson("qwerty", "track_01.toml")
				if err == nil {
					m.Qwerty = NewQwertyScreen(lesson)
					m.CurrentScreen = QwertyScreen
				}
			case "Vim Introduction":
				lesson, err := m.LessonMgr.LoadLesson("vim", "track_01.toml")
				if err == nil {
					m.Vim = NewVimScreen(lesson)
					m.CurrentScreen = VimScreen
				}
			case "Statistics":
				m.CurrentScreen = StatsScreen
			case "About":
				m.CurrentScreen = AboutScreen
			case "Configuration":
				m.CurrentScreen = ConfigScreen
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
	case AboutScreen:
		var a tea.Model
		a, cmd = m.About.Update(msg)
		m.About = a.(*AboutScreenModel)
	case ConfigScreen:
		var c tea.Model
		c, cmd = m.ConfigScr.Update(msg)
		m.ConfigScr = c.(*ConfigScreenModel)
	}

	return m, cmd
}

func (m *MainModel) View() string {
	switch m.CurrentScreen {
	case DashboardScreen:
		return m.Dashboard.View()
	case QwertyScreen:
		if m.Qwerty != nil { return m.Qwerty.View() }
	case VimScreen:
		if m.Vim != nil { return m.Vim.View() }
	case StatsScreen:
		return m.Stats.View()
	case AboutScreen:
		return m.About.View()
	case ConfigScreen:
		return m.ConfigScr.View()
	}
	return "Loading..."
}
