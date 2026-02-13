using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using Quibord.Core.Models;

namespace Quibord.Core.Engine;

public enum VimActionResult
{
    Continue,
    ExerciseComplete,
    LessonComplete,
    CheatDetected
}

public class VimLessonEngine
{
    public Lesson Lesson { get; private set; }
    public int CurrentExerciseIndex { get; private set; }
    public VimEngine Vim { get; private set; }
    public bool IsComplete { get; private set; }
    public uint CurrentKeystrokes { get; private set; }
    public Stopwatch Timer { get; private set; } = new();
    public bool StrictMode { get; set; }

    public VimLessonEngine(Lesson lesson, bool strictMode = false)
    {
        Lesson = lesson;
        StrictMode = strictMode;
        Vim = new VimEngine();
        ResetCurrentExercise();
    }

    public Exercise CurrentExercise => Lesson.Exercises[CurrentExerciseIndex];

    public VimActionResult HandleInput(char c)
    {
        if (!Timer.IsRunning && !IsComplete)
        {
            Timer.Start();
        }

        CurrentKeystrokes++;
        Vim.HandleInput(c);
        CheckCompletion();

        if (IsComplete)
        {
            Timer.Stop();
            return CurrentExerciseIndex + 1 < Lesson.Exercises.Count 
                ? VimActionResult.ExerciseComplete 
                : VimActionResult.LessonComplete;
        }

        return VimActionResult.Continue;
    }

    public uint CalculateEfficiency()
    {
        if (!CurrentExercise.OptimalKeystrokes.HasValue || CurrentExercise.OptimalKeystrokes == 0) return 100;
        if (CurrentKeystrokes == 0) return 0;
        uint score = (uint)((double)CurrentExercise.OptimalKeystrokes.Value / CurrentKeystrokes * 100);
        return Math.Min(100, score);
    }

    public void CheckCompletion()
    {
        var exercise = CurrentExercise;

        // 1. Check final content if defined
        if (!string.IsNullOrEmpty(exercise.ExpectedFinalContent))
        {
            string actual = string.Join(Environment.NewLine, Vim.Content).TrimEnd();
            string expected = exercise.ExpectedFinalContent.Replace("\r", "").Replace("\n", Environment.NewLine).TrimEnd();
            if (actual == expected)
            {
                IsComplete = true;
                return;
            }
        }

        // 2. Check target position if defined
        if (exercise.TargetPosition.HasValue)
        {
            var target = exercise.TargetPosition.Value;
            if (Vim.CursorLine == target.Item1 && Vim.CursorCol == target.Item2)
            {
                IsComplete = true;
                return;
            }
        }

        // 3. Special case: target 'X' character (navigation exercises)
        if (Vim.CursorLine < Vim.Content.Count)
        {
            string line = Vim.Content[Vim.CursorLine];
            if (Vim.CursorCol < line.Length && line[Vim.CursorCol] == 'X')
            {
                IsComplete = true;
                return;
            }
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
        var exercise = CurrentExercise;
        var lines = exercise.Content.Replace("\r", "").Split('\n').ToList();
        Vim = new VimEngine(lines);
        IsComplete = false;
        CurrentKeystrokes = 0;
        Timer.Reset();
    }
}
