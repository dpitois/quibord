using System.Diagnostics;
using Quibord.Core.Models;

namespace Quibord.Core.Engine;

public record KeyError(
    int Position,
    char Expected,
    char Pressed,
    DateTime Timestamp
);

public enum InputResult
{
    Correct,
    Error,
    Complete
}

public class QwertyEngine
{
    public Lesson Lesson { get; private set; }
    public int CurrentExerciseIndex { get; private set; }
    public string UserInput { get; private set; } = string.Empty;
    public List<KeyError> Errors { get; private set; } = new();
    public Stopwatch Timer { get; private set; } = new();
    public bool IsComplete { get; private set; }

    public QwertyEngine(Lesson lesson)
    {
        Lesson = lesson;
        CurrentExerciseIndex = 0;
    }

    public Exercise CurrentExercise => Lesson.Exercises[CurrentExerciseIndex];

    public InputResult HandleInput(char c)
    {
        if (!Timer.IsRunning && !IsComplete)
        {
            Timer.Start();
        }

        if (IsComplete) return InputResult.Complete;

        string targetContent = CurrentExercise.Content;
        if (UserInput.Length < targetContent.Length)
        {
            char expected = targetContent[UserInput.Length];
            if (c == expected)
            {
                UserInput += c;
                if (UserInput.Length == targetContent.Length)
                {
                    IsComplete = true;
                    Timer.Stop();
                    return InputResult.Complete;
                }
                return InputResult.Correct;
            }
            else
            {
                Errors.Add(new KeyError(UserInput.Length, expected, c, DateTime.UtcNow));
                return InputResult.Error;
            }
        }

        return InputResult.Correct;
    }

    public void HandleBackspace()
    {
        if (UserInput.Length > 0 && !IsComplete)
        {
            UserInput = UserInput[..^1];
        }
    }

    public bool NextExercise()
    {
        if (CurrentExerciseIndex + 1 < Lesson.Exercises.Count)
        {
            CurrentExerciseIndex++;
            ResetCurrentExercise();
            return true;
        }
        return false;
    }

    public void ResetCurrentExercise()
    {
        UserInput = string.Empty;
        Errors.Clear();
        Timer.Reset();
        IsComplete = false;
    }

    public double CalculateWpm()
    {
        double elapsedMinutes = Timer.Elapsed.TotalMinutes;
        if (elapsedMinutes <= 0) return 0;

        // Standard formula: (chars / 5) / minutes
        return (UserInput.Length / 5.0) / elapsedMinutes;
    }

    public double CalculateAccuracy()
    {
        int totalAttempts = UserInput.Length + Errors.Count;
        if (totalAttempts == 0) return 100.0;
        return (double)UserInput.Length / totalAttempts * 100.0;
    }

    public char? GetNextChar()
    {
        if (IsComplete || UserInput.Length >= CurrentExercise.Content.Length)
            return null;
        return CurrentExercise.Content[UserInput.Length];
    }
}
