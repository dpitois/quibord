package engine

import (
	"testing"
	"time"
)

func TestQwertyEngine(t *testing.T) {
	target := "hello"
	e := NewQwertyEngine(target)

	// Test initial state
	if e.GetProgress() != 0 {
		t.Errorf("expected progress 0, got %f", e.GetProgress())
	}

	// Test correct input
	e.HandleInput('h')
	if e.InputText != "h" {
		t.Errorf("expected input 'h', got %s", e.InputText)
	}
	if e.CorrectChars != 1 {
		t.Errorf("expected 1 correct char, got %d", e.CorrectChars)
	}

	// Test error input
	e.HandleInput('x') // Expected 'e'
	if e.InputText != "hx" {
		t.Errorf("expected input 'hx', got %s", e.InputText)
	}
	if e.ErrorCount != 1 {
		t.Errorf("expected 1 error, got %d", e.ErrorCount)
	}
	if e.ProblematicKeys['e'] != 1 {
		t.Errorf("expected 'e' to be problematic, got %d", e.ProblematicKeys['e'])
	}

	// Test Backspace
	e.HandleBackspace()
	if e.InputText != "h" {
		t.Errorf("expected input 'h' after backspace, got %s", e.InputText)
	}

	// Test completion
	e.HandleInput('e')
	e.HandleInput('l')
	e.HandleInput('l')
	e.HandleInput('o')

	if !e.IsFinished {
		t.Error("expected engine to be finished")
	}

	// Test WPM and Accuracy
	accuracy := e.GetAccuracy()
	if accuracy != 80.0 { // 4 correct out of 5 total attempts (h, x, e, l, l, o = 6 total? no: h, x(del), e, l, l, o = 5 chars typed in final string, but 6 total handleInput calls)
		// Wait, my logic counts TotalChars on HandleInput. h(1), x(2), e(3), l(4), l(5), o(6).
		// Correct: h, e, l, l, o (5). Accuracy = 5/6 * 100 = 83.33%
		expectedAccuracy := (5.0 / 6.0) * 100.0
		if accuracy < expectedAccuracy-0.1 || accuracy > expectedAccuracy+0.1 {
			t.Errorf("expected accuracy around %f, got %f", expectedAccuracy, accuracy)
		}
	}
}

func TestQwertyEngineWPM(t *testing.T) {
	e := NewQwertyEngine("hello world")
	e.Start()
	// Mock start time to 1 minute ago
	e.StartTime = time.Now().Add(-1 * time.Minute)
	
	for _, char := range "hello world" {
		e.HandleInput(char)
	}
	
	wpm := e.GetWPM()
	// "hello world" is 11 chars. 11/5 = 2.2 words. In 1 minute = 2.2 WPM.
	if wpm < 2.1 || wpm > 2.3 {
		t.Errorf("expected WPM around 2.2, got %f", wpm)
	}
}
