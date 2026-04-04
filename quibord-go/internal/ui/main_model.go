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
	Dashboard     tea.Model
	// Add other screens here as tea.Model
	Width  int
	Height int
}

func NewMainModel(cfg *models.Config) *MainModel {
	return &MainModel{
		CurrentScreen: DashboardScreen,
		Config:        cfg,
		// Dashboard will be initialized after NewMainModel or inside it
	}
}

func (m *MainModel) Init() tea.Cmd {
	return nil
}

func (m *MainModel) Update(msg tea.Msg) (tea.Model, tea.Cmd) {
	var cmd tea.Cmd
	switch msg := msg.(type) {
	case tea.KeyMsg:
		switch msg.String() {
		case "q", "ctrl+c":
			return m, tea.Quit
		}

	case tea.WindowSizeMsg:
		m.Width = msg.Width
		m.Height = msg.Height
	}

	// Route Update to current screen
	switch m.CurrentScreen {
	case DashboardScreen:
		m.Dashboard, cmd = m.Dashboard.Update(msg)
	}

	return m, cmd
}

func (m *MainModel) View() string {
	switch m.CurrentScreen {
	case DashboardScreen:
		return m.Dashboard.View()
	default:
		return "Screen not implemented yet..."
	}
}
