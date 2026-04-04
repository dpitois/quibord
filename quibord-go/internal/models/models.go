package models

import (
	"time"
)

type LessonCategory string

const (
	QwertyLetters     LessonCategory = "QwertyLetters"
	QwertySymbols     LessonCategory = "QwertySymbols"
	QwertyProblematic LessonCategory = "QwertyProblematic"
	QwertyWords       LessonCategory = "QwertyWords"
	QwertyCode        LessonCategory = "QwertyCode"
	VimNavigation     LessonCategory = "VimNavigation"
	VimEditing        LessonCategory = "VimEditing"
	VimTextObjects    LessonCategory = "VimTextObjects"
	VimAdvanced       LessonCategory = "VimAdvanced"
	Combined          LessonCategory = "Combined"
)

type DisplayMode string

const (
	TypeToCopy        DisplayMode = "TypeToCopy"
	VimNavigationMode DisplayMode = "VimNavigation"
	VimCommandMode    DisplayMode = "VimCommand"
	RefactorChallenge DisplayMode = "RefactorChallenge"
)

type Exercise struct {
	ID             string      `toml:"id"`
	Content        string      `toml:"content"`
	DisplayMode    DisplayMode `toml:"display_mode"`
	VimTarget      *VimTarget  `toml:"vim_target,omitempty"`
	Hint           string      `toml:"hint,omitempty"`
	Grid           []string    `toml:"grid,omitempty"`
	CursorStart    []int       `toml:"cursor_start,omitempty"`
	RequiredCmds   []string    `toml:"required_commands,omitempty"`
}

type VimTarget struct {
	StartPosition []int  `toml:"start_position"`
	TargetPosition []int `toml:"target_position"`
	RequiredCommand string `toml:"required_command"`
}

type Lesson struct {
	ID               string         `toml:"id"`
	Level            int            `toml:"level"`
	Category         LessonCategory `toml:"category"`
	Title            string         `toml:"title"`
	Description      string         `toml:"description"`
	Exercises        []Exercise     `toml:"exercises"`
	TargetWPM        int            `toml:"target_wpm"`
	TargetAccuracy   float64        `toml:"target_accuracy"`
	FocusKeys        []string       `toml:"focus_keys"`
	VimCommands      []string       `toml:"vim_commands"`
	Hints            []string       `toml:"hints"`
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
	ShowCheatsheet      bool   `toml:"show_cheatsheet"`
	StrictMode          bool   `toml:"strict_mode"`
	StartInNormalMode   bool   `toml:"start_in_normal_mode"`
	CheatSheetLayout    string `toml:"cheat_sheet_layout"`
}

type ProgressionConfig struct {
	DailyGoalMinutes   int  `toml:"daily_goal_minutes"`
	ReminderEnabled    bool `toml:"reminder_enabled"`
	AutoUnlockLessons  bool `toml:"auto_unlock_lessons"`
}

type UserProgress struct {
	UserID         string       `json:"user_id"`
	CreatedAt      time.Time    `json:"created_at"`
	LastSession    time.Time    `json:"last_session"`
	CurrentLevel   CurrentLevel `json:"current_level"`
	Sessions       []Session    `json:"sessions"`
	GlobalStats    GlobalStats  `json:"global_stats"`
	StreakDays     int          `json:"streak_days"`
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
	TotalSessions       int                `json:"total_sessions"`
	TotalTimeMinutes    int                `json:"total_time_minutes"`
	QwertyWPMBest       float64            `json:"qwerty_wpm_best"`
	QwertyWPMCurrent    float64            `json:"qwerty_wpm_current"`
	AccuracyBest        float64            `json:"accuracy_best"`
	AccuracyCurrent     float64            `json:"accuracy_current"`
	ProblematicKeys     map[string]int     `json:"problematic_keys"`
	VimCommandsMastered []string           `json:"vim_commands_mastered"`
	VimEfficiencyScore  float64            `json:"vim_efficiency_score"`
}
