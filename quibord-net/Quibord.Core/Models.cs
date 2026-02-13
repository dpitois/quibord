namespace Quibord.Core.Models;

public enum LessonCategory
{
    QwertyLetters,
    QwertySymbols,
    QwertyProblematic,
    QwertyWords,
    QwertyCode,
    VimNavigation,
    VimEditing,
    VimTextObjects,
    VimAdvanced,
    Combined
}

public enum DisplayMode
{
    TypeToCopy,
    VimNavigation,
    VimCommand,
    RefactorChallenge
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
