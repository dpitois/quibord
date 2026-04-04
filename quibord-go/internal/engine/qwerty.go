package engine

import (
	"time"
)

type CharState int

const (
	StateNone CharState = iota
	StateCorrect
	StateError
)

type QwertyEngine struct {
	TargetText      string
	InputText       string
	StartTime       time.Time
	EndTime         time.Time
	TotalChars      int
	CorrectChars    int
	ErrorCount      int
	IsFinished      bool
	ProblematicKeys map[rune]int
}

func NewQwertyEngine(target string) *QwertyEngine {
	return &QwertyEngine{
		TargetText:      target,
		ProblematicKeys: make(map[rune]int),
	}
}

func (e *QwertyEngine) Start() {
	e.StartTime = time.Now()
}

func (e *QwertyEngine) HandleInput(char rune) {
	if e.IsFinished {
		return
	}

	if e.StartTime.IsZero() {
		e.Start()
	}

	expectedChars := []rune(e.TargetText)
	currentIndex := len([]rune(e.InputText))

	if currentIndex < len(expectedChars) {
		expected := expectedChars[currentIndex]
		if char == expected {
			e.CorrectChars++
		} else {
			e.ErrorCount++
			e.ProblematicKeys[expected]++
		}
		e.InputText += string(char)
		e.TotalChars++

		if len([]rune(e.InputText)) == len(expectedChars) {
			e.Finish()
		}
	}
}

func (e *QwertyEngine) HandleBackspace() {
	if e.IsFinished || len(e.InputText) == 0 {
		return
	}

	inputRunes := []rune(e.InputText)
	lastChar := inputRunes[len(inputRunes)-1]
	targetRunes := []rune(e.TargetText)
	expected := targetRunes[len(inputRunes)-1]

	if lastChar == expected {
		e.CorrectChars--
	}

	e.InputText = string(inputRunes[:len(inputRunes)-1])
}

func (e *QwertyEngine) Finish() {
	e.EndTime = time.Now()
	e.IsFinished = true
}

func (e *QwertyEngine) GetWPM() float64 {
	duration := e.GetDuration()
	if duration.Seconds() == 0 {
		return 0
	}
	words := float64(len(e.InputText)) / 5.0
	return words / (duration.Minutes())
}

func (e *QwertyEngine) GetAccuracy() float64 {
	if e.TotalChars == 0 {
		return 100.0
	}
	return (float64(e.CorrectChars) / float64(e.TotalChars)) * 100.0
}

func (e *QwertyEngine) GetDuration() time.Duration {
	if e.StartTime.IsZero() {
		return 0
	}
	if e.IsFinished {
		return e.EndTime.Sub(e.StartTime)
	}
	return time.Since(e.StartTime)
}

func (e *QwertyEngine) GetProgress() float64 {
	if len(e.TargetText) == 0 {
		return 0
	}
	return float64(len(e.InputText)) / float64(len(e.TargetText))
}

func (e *QwertyEngine) GetCharState(index int) CharState {
	inputRunes := []rune(e.InputText)
	targetRunes := []rune(e.TargetText)

	if index >= len(inputRunes) {
		return StateNone
	}

	if inputRunes[index] == targetRunes[index] {
		return StateCorrect
	}
	return StateError
}
