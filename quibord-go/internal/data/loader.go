package data

import (
	"fmt"
	"os"
	"path/filepath"

	"github.com/pelletier/go-toml/v2"
	"github.com/yourusername/quibord/quibord-go/internal/models"
)

type LessonManager struct {
	BaseDir string
}

func NewLessonManager(baseDir string) *LessonManager {
	return &LessonManager{BaseDir: baseDir}
}

func (m *LessonManager) LoadLesson(category, filename string) (*models.Lesson, error) {
	path := filepath.Join(m.BaseDir, "lessons", category, filename)
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, fmt.Errorf("failed to read lesson file: %w", err)
	}

	var lesson models.Lesson
	if err := toml.Unmarshal(data, &lesson); err != nil {
		return nil, fmt.Errorf("failed to unmarshal lesson: %w", err)
	}

	return &lesson, nil
}

func (m *LessonManager) ListLessons(category string) ([]string, error) {
	dir := filepath.Join(m.BaseDir, "lessons", category)
	entries, err := os.ReadDir(dir)
	if err != nil {
		return nil, fmt.Errorf("failed to read directory: %w", err)
	}

	var lessons []string
	for _, entry := range entries {
		if !entry.IsDir() && filepath.Ext(entry.Name()) == ".toml" {
			lessons = append(lessons, entry.Name())
		}
	}
	return lessons, nil
}

func LoadConfig(path string) (*models.Config, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, fmt.Errorf("failed to read config file: %w", err)
	}

	var config models.Config
	if err := toml.Unmarshal(data, &config); err != nil {
		return nil, fmt.Errorf("failed to unmarshal config: %w", err)
	}

	return &config, nil
}
