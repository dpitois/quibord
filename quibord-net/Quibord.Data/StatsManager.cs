using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.Json;
using System.Text.Json.Serialization;
using Quibord.Core.Models;

namespace Quibord.Data;

public class StatsManager
{
    private readonly string _filePath;
    private UserProgress _progress;
    private readonly JsonSerializerOptions _options;

    public UserProgress Progress => _progress;

    public StatsManager(string dataPath)
    {
        _filePath = Path.Combine(dataPath, "stats", "progress.json");
        _options = new JsonSerializerOptions
        {
            WriteIndented = true,
            PropertyNamingPolicy = JsonNamingPolicy.SnakeCaseLower,
            Converters = { new JsonStringEnumConverter(JsonNamingPolicy.SnakeCaseLower) }
        };

        if (File.Exists(_filePath))
        {
            try
            {
                string json = File.ReadAllText(_filePath);
                _progress = JsonSerializer.Deserialize<UserProgress>(json, _options) ?? CreateDefaultProgress();
            }
            catch
            {
                _progress = CreateDefaultProgress();
            }
        }
        else
        {
            _progress = CreateDefaultProgress();
            Save();
        }
    }

    private UserProgress CreateDefaultProgress()
    {
        var now = DateTime.UtcNow;
        return new UserProgress(
            UserId: Guid.NewGuid().ToString(),
            CreatedAt: now,
            LastSession: now,
            CurrentLevel: new CurrentLevel(),
            Sessions: new List<Session>(),
            GlobalStats: new GlobalStats(),
            StreakDays: 0,
            BestStreak: 0
        );
    }

    public void Save()
    {
        string? dir = Path.GetDirectoryName(_filePath);
        if (!string.IsNullOrEmpty(dir) && !Directory.Exists(dir))
            Directory.CreateDirectory(dir);

        string json = JsonSerializer.Serialize(_progress, _options);
        File.WriteAllText(_filePath, json);
    }

    public void RecordSession(Session session)
    {
        UpdateStreak(session.Date);
        UpdateGlobalStats(session);

        _progress.Sessions.Add(session);
        _progress = _progress with { LastSession = DateTime.UtcNow };

        Save();
    }

    private void UpdateStreak(DateTime sessionDate)
    {
        var today = DateTime.UtcNow.Date;
        var lastDate = _progress.LastSession.Date;

        if (lastDate == today)
        {
            // Same day, no change
        }
        else if (lastDate.AddDays(1) == today)
        {
            // Consecutive day
            uint newStreak = _progress.StreakDays + 1;
            uint bestStreak = Math.Max(newStreak, _progress.BestStreak);
            _progress = _progress with { StreakDays = newStreak, BestStreak = bestStreak };
        }
        else
        {
            // Streak broken
            _progress = _progress with { StreakDays = 1 };
        }
    }

    private void UpdateGlobalStats(Session session)
    {
        var stats = _progress.GlobalStats;
        
        uint totalSessions = stats.TotalSessions + 1;
        uint totalTime = stats.TotalTimeMinutes + (session.DurationSeconds / 60);
        uint totalExercises = stats.TotalExercisesCompleted + session.ExercisesCompleted;
        uint totalChars = stats.TotalCharactersTyped + session.TotalCharacters;
        
        double bestWpm = Math.Max(stats.QwertyWpmBest, session.WpmMax);
        
        double currentWpm = stats.QwertyWpmCurrent;
        if (totalChars > 0)
        {
            currentWpm = ((stats.QwertyWpmCurrent * (double)(totalChars - session.TotalCharacters)) 
                         + (session.WpmAvg * session.TotalCharacters)) / totalChars;
        }

        double bestAcc = Math.Max(stats.AccuracyBest, session.AccuracyAvg);
        double currentAcc = ((stats.AccuracyCurrent * (totalSessions - 1)) + session.AccuracyAvg) / totalSessions;

        var updatedKeys = UpdateProblematicKeys(stats.ProblematicKeys, session.Errors);

        _progress = _progress with { 
            GlobalStats = stats with {
                TotalSessions = totalSessions,
                TotalTimeMinutes = totalTime,
                TotalExercisesCompleted = totalExercises,
                TotalCharactersTyped = totalChars,
                QwertyWpmBest = bestWpm,
                QwertyWpmCurrent = currentWpm,
                AccuracyBest = bestAcc,
                AccuracyCurrent = currentAcc,
                ProblematicKeys = updatedKeys
            }
        };
    }

    private List<KeyStat> UpdateProblematicKeys(List<KeyStat> currentKeys, List<KeyError> errors)
    {
        var keysMap = currentKeys.ToDictionary(k => k.Key, k => k);
        var sessionErrors = errors.GroupBy(e => e.Expected)
                                 .ToDictionary(g => g.Key, g => (uint)g.Count());

        foreach (var (key, errorCount) in sessionErrors)
        {
            if (keysMap.TryGetValue(key, out var existing))
            {
                uint newErrors = existing.ErrorCount + errorCount;
                uint newPresses = existing.TotalPresses + errorCount; 
                keysMap[key] = existing with { 
                    ErrorCount = newErrors, 
                    TotalPresses = newPresses,
                    Accuracy = 1.0 - ((double)newErrors / newPresses)
                };
            }
            else
            {
                keysMap[key] = new KeyStat(key, errorCount, errorCount, 0.0);
            }
        }

        return keysMap.Values.ToList();
    }

    public List<(string Day, double Minutes)> GetLast7DaysActivity()
    {
        var activity = new List<(string, double)>();
        var today = DateTime.UtcNow.Date;

        for (int i = 6; i >= 0; i--)
        {
            var date = today.AddDays(-i);
            var duration = _progress.Sessions
                .Where(s => s.Date.Date == date)
                .Sum(s => (double)s.DurationSeconds / 60.0);

            activity.Add((date.ToString("ddd"), duration));
        }
        return activity;
    }

    public Dictionary<char, double> GetErrorRatesMap()
    {
        return _progress.GlobalStats.ProblematicKeys
            .Where(k => k.TotalPresses > 0)
            .ToDictionary(k => k.Key, k => (double)k.ErrorCount / k.TotalPresses);
    }

    public LessonSummary GetLessonSummary(string lessonId)
    {
        var sessions = _progress.Sessions.Where(s => s.LessonId == lessonId).ToList();
        if (sessions.Count == 0) return new LessonSummary(0, 0, 0);

        return new LessonSummary(
            sessions.Count,
            sessions.Max(s => s.WpmMax),
            sessions.Max(s => s.AccuracyAvg)
        );
    }
}

public record LessonSummary(int CompletionCount, double BestWpm, double BestAccuracy);
