using FluentAssertions;
using Quibord.Core.Engine;
using Quibord.Core.Models;
using System;
using System.Collections.Generic;
using System.Threading;
using Xunit;

namespace Quibord.Tests;

public class QwertyEngineTests
{
    private Lesson CreateMockLesson()
    {
        return new Lesson(
            Id: "test_lesson",
            Level: 1,
            Category: LessonCategory.QwertyLetters,
            Title: "Test Lesson",
            Description: "A lesson for testing",
            Exercises: new List<Exercise>
            {
                new Exercise("ex1", "abc"),
                new Exercise("ex2", "def")
            },
            TargetWpm: 40,
            TargetAccuracy: 95,
            FocusKeys: new List<char> { 'a', 'b', 'c' },
            Hints: new List<string>(),
            EstimatedDurationMinutes: 5
        );
    }

    [Fact]
    public void Constructor_ShouldInitializeCorrectly()
    {
        var lesson = CreateMockLesson();
        var engine = new QwertyEngine(lesson);

        engine.Lesson.Should().Be(lesson);
        engine.CurrentExerciseIndex.Should().Be(0);
        engine.UserInput.Should().BeEmpty();
        engine.Errors.Should().BeEmpty();
        engine.IsComplete.Should().BeFalse();
        engine.Timer.IsRunning.Should().BeFalse();
    }

    [Fact]
    public void HandleInput_CorrectChar_ShouldUpdateState()
    {
        var engine = new QwertyEngine(CreateMockLesson());
        
        var result = engine.HandleInput('a');

        result.Should().Be(InputResult.Correct);
        engine.UserInput.Should().Be("a");
        engine.Errors.Should().BeEmpty();
        engine.Timer.IsRunning.Should().BeTrue();
    }

    [Fact]
    public void HandleInput_IncorrectChar_ShouldRecordError()
    {
        var engine = new QwertyEngine(CreateMockLesson());
        
        var result = engine.HandleInput('x');

        result.Should().Be(InputResult.Error);
        engine.UserInput.Should().BeEmpty();
        engine.Errors.Should().HaveCount(1);
        engine.Errors[0].Expected.Should().Be('a');
        engine.Errors[0].Pressed.Should().Be('x');
    }

    [Fact]
    public void HandleInput_LastChar_ShouldCompleteExercise()
    {
        var engine = new QwertyEngine(CreateMockLesson());
        
        engine.HandleInput('a');
        engine.HandleInput('b');
        var result = engine.HandleInput('c');

        result.Should().Be(InputResult.Complete);
        engine.UserInput.Should().Be("abc");
        engine.IsComplete.Should().BeTrue();
        engine.Timer.IsRunning.Should().BeFalse();
    }

    [Fact]
    public void HandleBackspace_ShouldRemoveLastChar()
    {
        var engine = new QwertyEngine(CreateMockLesson());
        engine.HandleInput('a');
        engine.HandleInput('b');

        engine.HandleBackspace();

        engine.UserInput.Should().Be("a");
    }

    [Fact]
    public void CalculateAccuracy_ShouldReturnCorrectPercentage()
    {
        var engine = new QwertyEngine(CreateMockLesson());
        
        engine.HandleInput('a'); // Correct
        engine.HandleInput('x'); // Error
        engine.HandleInput('b'); // Correct
        
        // 2 correct, 1 error -> 2/3 accuracy
        engine.CalculateAccuracy().Should().BeApproximately(66.67, 0.01);
    }

    [Fact]
    public void NextExercise_ShouldAdvanceAndReset()
    {
        var engine = new QwertyEngine(CreateMockLesson());
        engine.HandleInput('a');
        engine.HandleInput('b');
        engine.HandleInput('c');

        bool hasNext = engine.NextExercise();

        hasNext.Should().BeTrue();
        engine.CurrentExerciseIndex.Should().Be(1);
        engine.UserInput.Should().BeEmpty();
        engine.IsComplete.Should().BeFalse();
        engine.CurrentExercise.Content.Should().Be("def");
    }

    [Fact]
    public void GetNextChar_ShouldReturnExpectedChar()
    {
        var engine = new QwertyEngine(CreateMockLesson());
        
        engine.GetNextChar().Should().Be('a');
        engine.HandleInput('a');
        engine.GetNextChar().Should().Be('b');
    }
}
