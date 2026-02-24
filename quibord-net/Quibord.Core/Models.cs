using System;
using System.Collections.Generic;

namespace Quibord.Core.Models;

public enum LessonCategory
{
    QwertyLetters, QwertySymbols, QwertyProblematic, QwertyWords, QwertyCode,
    VimNavigation, VimEditing, VimTextObjects, VimAdvanced,
    Combined
}

public enum DisplayMode
{
    TypeToCopy, VimNavigation, VimCommand, RefactorChallenge
}

public record Exercise(
    string Id,
    string Content,
    DisplayMode DisplayMode = DisplayMode.TypeToCopy,
    string? Hint = null,
    string? Task = null,
    string? ExpectedFinalContent = null,
    (int Line, int Col)? TargetPosition = null,
    uint? OptimalKeystrokes = null
);

public record Lesson(
    string Id,
    uint Level,
    LessonCategory Category,
    string Title,
    string Description,
    List<Exercise> Exercises,
    uint TargetWpm,
    float TargetAccuracy,
    List<char> FocusKeys,
    List<string> Hints,
    uint EstimatedDurationMinutes
);

// --- Stats Models ---

public record KeyStat(
    char Key,
    uint ErrorCount,
    uint TotalPresses,
    double Accuracy
);

public record GlobalStats(
    uint TotalSessions = 0,
    uint TotalTimeMinutes = 0,
    uint TotalExercisesCompleted = 0,
    uint TotalCharactersTyped = 0,
    double QwertyWpmBest = 0,
    double QwertyWpmCurrent = 0,
    double AccuracyBest = 0,
    double AccuracyCurrent = 0,
    List<KeyStat>? ProblematicKeys = null
)
{
    public List<KeyStat> ProblematicKeys { get; init; } = ProblematicKeys ?? new();
}

public record CurrentLevel(
    uint QwertyLevel = 1,
    uint VimLevel = 1,
    uint CombinedLevel = 1,
    bool VimIntroComplete = false
);

public record Session(
    string LessonId,
    DateTime Date,
    uint DurationSeconds,
    uint ExercisesCompleted,
    uint TotalCharacters,
    double WpmAvg,
    double WpmMax,
    double AccuracyAvg,
    List<KeyError> Errors
);

public record UserProgress(
    string UserId,
    DateTime CreatedAt,
    DateTime LastSession,
    CurrentLevel CurrentLevel,
    List<Session> Sessions,
    GlobalStats GlobalStats,
    uint StreakDays,
    uint BestStreak
);

// We need KeyError here too if it's used in Session
public record KeyError(
    int Position,
    char Expected,
    char Pressed,
    DateTime Timestamp
);
