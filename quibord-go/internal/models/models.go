package models

import (
	"time"
)

type LessonCategory string

const (
	QwertyLetters     LessonCategory = "qwerty_letters"
	QwertySymbols     LessonCategory = "qwerty_symbols"
	QwertyProblematic LessonCategory = "qwerty_problematic"
	QwertyWords       LessonCategory = "qwerty_words"
	QwertyCode        LessonCategory = "qwerty_code"
	VimNavigation     LessonCategory = "vim_navigation"
	VimEditing        LessonCategory = "vim_editing"
	VimTextObjects    LessonCategory = "vim_text_objects"
	VimAdvanced       LessonCategory = "vim_advanced"
	Combined          LessonCategory = "combined"
)

type DisplayMode string

const (
	TypeToCopy        DisplayMode = "type_to_copy"
	VimNavigationMode DisplayMode = "vim_navigation"
	VimCommandMode    DisplayMode = "vim_command"
	RefactorChallenge DisplayMode = "refactor_challenge"
)

type Exercise struct {
	ID                   string      `toml:"id"`
	Content              string      `toml:"content"`
	DisplayMode          DisplayMode `toml:"display_mode"`
	Task                 string      `toml:"task"`
	ExpectedFinalContent string      `toml:"expected_final_content"`
	TargetLineCol        []int       `toml:"target_line_col"`
	Hint                 string      `toml:"hint"`
	Grid                 []string    `toml:"grid"`
	CursorStart          []int       `toml:"cursor_start"`
	RequiredCmds         []string    `toml:"required_commands"`
}

type Lesson struct {
	ID                string         `toml:"id"`
	Level             int            `toml:"level"`
	Category          LessonCategory `toml:"category"`
	Title             string         `toml:"title"`
	Description       string         `toml:"description"`
	Exercises         []Exercise     `toml:"exercises"`
	TargetWPM         int            `toml:"target_wpm"`
	TargetAccuracy    float64        `toml:"target_accuracy"`
	FocusKeys         []string       `toml:"focus_keys"`
	VimCommands       []string       `toml:"vim_commands"`
	Hints             []string       `toml:"hints"`
	EstimatedDuration int            `toml:"estimated_duration_minutes"`
}

type Config struct {
	General     GeneralConfig     `toml:"general"`
	Qwerty      QwertyConfig      `toml:"qwerty"`
	Vim         VimConfig         `toml:"vim"`
	Progression ProgressionConfig `toml:"progression"`
}

type GeneralConfig struct {
	Theme        string `toml:"theme"`
	ShowKeyboard bool   `toml:"show_keyboard"`
	SoundEnabled bool   `toml:"sound_enabled"`
	AutoAdvance  bool   `toml:"auto_advance"`
	Language     string `toml:"language"`
}

type QwertyConfig struct {
	TargetWPM            int     `toml:"target_wpm"`
	MinAccuracy          float64 `toml:"min_accuracy"`
	LessonTimeoutSeconds int     `toml:"lesson_timeout_seconds"`
	ShowAzertyOverlay    bool    `toml:"show_azerty_overlay"`
}

type VimConfig struct {
	ShowCheatsheet    bool   `toml:"show_cheatsheet"`
	StrictMode        bool   `toml:"strict_mode"`
	StartInNormalMode bool   `toml:"start_in_normal_mode"`
	CheatSheetLayout  string `toml:"cheat_sheet_layout"`
}

type ProgressionConfig struct {
	DailyGoalMinutes  int  `toml:"daily_goal_minutes"`
	ReminderEnabled   bool `toml:"reminder_enabled"`
	AutoUnlockLessons bool `toml:"auto_unlock_lessons"`
}

type UserProgress struct {
	UserID       string       `json:"user_id"`
	CreatedAt    time.Time    `json:"created_at"`
	LastSession  time.Time    `json:"last_session"`
	CurrentLevel CurrentLevel `json:"current_level"`
	Sessions     []Session    `json:"sessions"`
	GlobalStats  GlobalStats  `json:"global_stats"`
	StreakDays   int          `json:"streak_days"`
}

type CurrentLevel struct {
	QwertyLevel      int  `json:"qwerty_level"`
	VimLevel         int  `json:"vim_level"`
	VimIntroComplete bool `json:"vim_intro_complete"`
}

type Session struct {
	Date               time.Time        `json:"date"`
	DurationSeconds    int              `json:"duration_seconds"`
	LessonID           string           `json:"lesson_id"`
	ExercisesCompleted int              `json:"exercises_completed"`
	WPMAvg             float64          `json:"wpm_avg"`
	AccuracyAvg        float64          `json:"accuracy_avg"`
	Errors             []KeyError       `json:"errors"`
	VimCommandsUsed    []VimCommandStat `json:"vim_commands_used"`
}

type KeyError struct {
	Expected  string    `json:"expected"`
	Pressed   string    `json:"pressed"`
	Timestamp time.Time `json:"timestamp"`
	Context   string    `json:"context"`
}

type VimCommandStat struct {
	Command        string `json:"command"`
	Count          int    `json:"count"`
	CorrectContext bool   `json:"correct_context"`
}

type GlobalStats struct {
	TotalSessions       int            `json:"total_sessions"`
	TotalTimeMinutes    int            `json:"total_time_minutes"`
	QwertyWPMBest       float64        `json:"qwerty_wpm_best"`
	QwertyWPMCurrent    float64        `json:"qwerty_wpm_current"`
	AccuracyBest        float64        `json:"accuracy_best"`
	AccuracyCurrent     float64        `json:"accuracy_current"`
	ProblematicKeys     map[string]int `json:"problematic_keys"`
	VimCommandsMastered []string       `json:"vim_commands_mastered"`
	VimEfficiencyScore  float64        `json:"vim_efficiency_score"`
}

func (p *UserProgress) AddSession(s Session) {
	p.Sessions = append(p.Sessions, s)
	p.LastSession = s.Date
	p.GlobalStats.TotalSessions++
	p.GlobalStats.TotalTimeMinutes += s.DurationSeconds / 60

	// Update QWERTY stats if applicable
	if s.WPMAvg > 0 {
		p.GlobalStats.QwertyWPMCurrent = s.WPMAvg
		if s.WPMAvg > p.GlobalStats.QwertyWPMBest {
			p.GlobalStats.QwertyWPMBest = s.WPMAvg
		}
	}

	if s.AccuracyAvg > 0 {
		p.GlobalStats.AccuracyCurrent = s.AccuracyAvg
		if s.AccuracyAvg > p.GlobalStats.AccuracyBest {
			p.GlobalStats.AccuracyBest = s.AccuracyAvg
		}
	}

	// Update Problematic Keys
	if p.GlobalStats.ProblematicKeys == nil {
		p.GlobalStats.ProblematicKeys = make(map[string]int)
	}
	for _, err := range s.Errors {
		p.GlobalStats.ProblematicKeys[err.Expected]++
	}
}

