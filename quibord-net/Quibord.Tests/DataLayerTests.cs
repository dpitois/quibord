using FluentAssertions;
using Quibord.Core.Models;
using Quibord.Data;
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using Xunit;

namespace Quibord.Tests;

public class DataLayerTests : IDisposable
{
    private readonly string _tempPath;

    public DataLayerTests()
    {
        _tempPath = Path.Combine(Path.GetTempPath(), "QuibordTests_" + Guid.NewGuid());
        Directory.CreateDirectory(_tempPath);
    }

    public void Dispose()
    {
        if (Directory.Exists(_tempPath))
            Directory.Delete(_tempPath, true);
    }

    [Fact]
    public void ConfigManager_ShouldSaveAndLoadConfig()
    {
        var manager = new ConfigManager(_tempPath);
        manager.Config.Theme = "Nord";
        manager.Config.TargetWpm = 75;
        manager.Save();

        var newManager = new ConfigManager(_tempPath);
        newManager.Config.Theme.Should().Be("Nord");
        newManager.Config.TargetWpm.Should().Be(75);
    }

    [Fact]
    public void StatsManager_ShouldRecordSessionsAndCalculateStats()
    {
        var manager = new StatsManager(_tempPath);
        var session = new Session(
            LessonId: "lesson1",
            Date: DateTime.UtcNow,
            DurationSeconds: 60,
            ExercisesCompleted: 1,
            TotalCharacters: 100,
            WpmAvg: 20,
            WpmMax: 25,
            AccuracyAvg: 90,
            Errors: new List<KeyError> { new KeyError(0, 'a', 'b', DateTime.UtcNow) }
        );

        manager.RecordSession(session);

        manager.Progress.Sessions.Should().HaveCount(1);
        manager.Progress.GlobalStats.TotalSessions.Should().Be(1);
        manager.Progress.GlobalStats.TotalCharactersTyped.Should().Be(100);
        manager.Progress.GlobalStats.QwertyWpmBest.Should().Be(25);
        manager.Progress.GlobalStats.ProblematicKeys.Should().Contain(k => k.Key == 'a');
    }

    [Fact]
    public void LessonManager_ShouldLoadLessonsFromFiles()
    {
        // Setup mock lesson structure
        string qwertyDir = Path.Combine(_tempPath, "qwerty");
        Directory.CreateDirectory(qwertyDir);
        
        string tomlContent = @"
id = ""test_lesson""
level = 1
category = ""qwerty_letters""
title = ""Test Lesson""
description = ""Test Description""
target_wpm = 40
target_accuracy = 95.0
focus_keys = ['a', 'b']
hints = []
estimated_duration_minutes = 5

[[exercises]]
id = ""ex1""
content = ""ab""
";
        File.WriteAllText(Path.Combine(qwertyDir, "lesson.toml"), tomlContent);

        var manager = new LessonManager();
        manager.LoadFromDirectory(_tempPath);

        var lessons = manager.GetQwertyLessons();
        lessons.Should().HaveCount(1);
        lessons[0].Id.Should().Be("test_lesson");
        lessons[0].Exercises.Should().HaveCount(1);
        lessons[0].Exercises[0].Content.Should().Be("ab");
    }
}
