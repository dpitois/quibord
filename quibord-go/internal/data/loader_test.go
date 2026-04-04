package data

import (
	"os"
	"path/filepath"
	"testing"
)

func TestLessonManager(t *testing.T) {
	// Create a temporary directory for testing
	tmpDir := t.TempDir()
	lessonDir := filepath.Join(tmpDir, "qwerty") // No "lessons" subdirectory here
	if err := os.MkdirAll(lessonDir, 0755); err != nil {
		t.Fatalf("failed to create test directory: %v", err)
	}

	testLesson := `
id = "test_lesson"
level = 1
category = "qwerty_letters"
title = "Test"
description = "Test lesson"
target_wpm = 40
target_accuracy = 95.0

[[exercises]]
id = "ex1"
content = "asdf"
display_mode = "type_to_copy"
`
	err := os.WriteFile(filepath.Join(lessonDir, "level_01.toml"), []byte(testLesson), 0644)
	if err != nil {
		t.Fatalf("failed to write test lesson: %v", err)
	}

	m := NewLessonManager(tmpDir)
	lesson, err := m.LoadLesson("qwerty", "level_01.toml")
	if err != nil {
		t.Fatalf("failed to load lesson: %v", err)
	}

	if lesson.ID != "test_lesson" {
		t.Errorf("expected ID test_lesson, got %s", lesson.ID)
	}
	if len(lesson.Exercises) != 1 {
		t.Errorf("expected 1 exercise, got %d", len(lesson.Exercises))
	}
	if lesson.Exercises[0].Content != "asdf" {
		t.Errorf("expected content asdf, got %s", lesson.Exercises[0].Content)
	}
}

func TestLoadConfig(t *testing.T) {
	tmpFile := filepath.Join(t.TempDir(), "config.toml")
	testConfig := `
[general]
theme = "dracula"
show_keyboard = true

[qwerty]
target_wpm = 60
`
	if err := os.WriteFile(tmpFile, []byte(testConfig), 0644); err != nil {
		t.Fatalf("failed to write test config: %v", err)
	}

	cfg, err := LoadConfig(tmpFile)
	if err != nil {
		t.Fatalf("failed to load config: %v", err)
	}

	if cfg.General.Theme != "dracula" {
		t.Errorf("expected theme dracula, got %s", cfg.General.Theme)
	}
	if cfg.Qwerty.TargetWPM != 60 {
		t.Errorf("expected WPM 60, got %d", cfg.Qwerty.TargetWPM)
	}
}
