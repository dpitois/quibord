package data

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"

	"github.com/yourusername/quibord/quibord-go/internal/models"
)

type StatsManager struct {
	FilePath string
}

func NewStatsManager(baseDir string) *StatsManager {
	return &StatsManager{
		FilePath: filepath.Join(baseDir, "stats", "progress.json"),
	}
}

func (m *StatsManager) LoadProgress() (*models.UserProgress, error) {
	if _, err := os.Stat(m.FilePath); os.IsNotExist(err) {
		return &models.UserProgress{
			GlobalStats: models.GlobalStats{
				ProblematicKeys: make(map[string]int),
			},
		}, nil
	}

	data, err := os.ReadFile(m.FilePath)
	if err != nil {
		return nil, fmt.Errorf("failed to read stats file: %w", err)
	}

	var progress models.UserProgress
	if err := json.Unmarshal(data, &progress); err != nil {
		return nil, fmt.Errorf("failed to unmarshal stats: %w", err)
	}

	if progress.GlobalStats.ProblematicKeys == nil {
		progress.GlobalStats.ProblematicKeys = make(map[string]int)
	}

	return &progress, nil
}

func (m *StatsManager) SaveProgress(progress *models.UserProgress) error {
	dir := filepath.Dir(m.FilePath)
	if err := os.MkdirAll(dir, 0755); err != nil {
		return fmt.Errorf("failed to create stats directory: %w", err)
	}

	data, err := json.MarshalIndent(progress, "", "  ")
	if err != nil {
		return fmt.Errorf("failed to marshal stats: %w", err)
	}

	if err := os.WriteFile(m.FilePath, data, 0644); err != nil {
		return fmt.Errorf("failed to write stats file: %w", err)
	}

	return nil
}
