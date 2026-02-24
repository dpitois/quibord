using Quibord.Core.Models;
using Tomlyn;
using Tomlyn.Model;

namespace Quibord.Data;

public class LessonManager
{
    private readonly Dictionary<string, Lesson> _lessons = new();

    public void LoadFromDirectory(string path)
    {
        var lessonDirs = new[] { "qwerty", "vim", "combined" };

        foreach (var dir in lessonDirs)
        {
            var fullPath = Path.Combine(path, dir);
            if (!Directory.Exists(fullPath)) continue;

            foreach (var file in Directory.GetFiles(fullPath, "*.toml", SearchOption.AllDirectories))
            {
                try
                {
                    var lesson = LoadLessonFile(file);
                    if (lesson != null)
                    {
                        _lessons[lesson.Id] = lesson;
                    }
                }
                catch (Exception ex)
                {
                    Console.WriteLine($"Error loading lesson {file}: {ex.Message}");
                }
            }
        }
    }

    private Lesson? LoadLessonFile(string filePath)
    {
        var tomlContent = File.ReadAllText(filePath);
        var toml = Toml.ToModel(tomlContent);

        var exercises = new List<Exercise>();
        if (toml.TryGetValue("exercises", out var exercisesObj))
        {
            if (exercisesObj is TomlTableArray tableArray)
            {
                foreach (var table in tableArray)
                {
                    exercises.Add(new Exercise(
                        Id: GetString(table, "id"),
                        Content: GetString(table, "content"),
                        DisplayMode: ParseEnum<DisplayMode>(GetString(table, "display_mode", "type_to_copy")),
                        Hint: GetOptionalString(table, "hint"),
                        Task: GetOptionalString(table, "task"),
                        ExpectedFinalContent: GetOptionalString(table, "expected_final_content"),
                        TargetPosition: GetTargetPosition(table),
                        OptimalKeystrokes: GetOptionalUint(table, "optimal_keystrokes")
                    ));
                }
            }
            else if (exercisesObj is TomlArray exercisesArray)
            {
                foreach (var item in exercisesArray)
                {
                    if (item is TomlTable table)
                    {
                        exercises.Add(new Exercise(
                            Id: GetString(table, "id"),
                            Content: GetString(table, "content"),
                            DisplayMode: ParseEnum<DisplayMode>(GetString(table, "display_mode", "type_to_copy")),
                            Hint: GetOptionalString(table, "hint"),
                            Task: GetOptionalString(table, "task"),
                            ExpectedFinalContent: GetOptionalString(table, "expected_final_content"),
                            TargetPosition: GetTargetPosition(table),
                            OptimalKeystrokes: GetOptionalUint(table, "optimal_keystrokes")
                        ));
                    }
                }
            }
        }

        return new Lesson(
            Id: GetString(toml, "id"),
            Level: (uint)GetLong(toml, "level"),
            Category: ParseEnum<LessonCategory>(GetString(toml, "category")),
            Title: GetString(toml, "title"),
            Description: GetString(toml, "description"),
            Exercises: exercises,
            TargetWpm: (uint)GetLong(toml, "target_wpm"),
            TargetAccuracy: (float)GetDouble(toml, "target_accuracy"),
            FocusKeys: GetCharList(toml, "focus_keys"),
            Hints: GetStringList(toml, "hints"),
            EstimatedDurationMinutes: (uint)GetLong(toml, "estimated_duration_minutes")
        );
    }

    public List<Lesson> GetAllLessons() => _lessons.Values.OrderBy(l => l.Level).ToList();

    public List<Lesson> GetQwertyLessons() => _lessons.Values
        .Where(l => l.Category is LessonCategory.QwertyLetters or LessonCategory.QwertySymbols or LessonCategory.QwertyProblematic or LessonCategory.QwertyWords or LessonCategory.QwertyCode)
        .OrderBy(l => l.Level).ToList();

    public List<Lesson> GetVimLessons() => _lessons.Values
        .Where(l => l.Category is LessonCategory.VimNavigation or LessonCategory.VimEditing or LessonCategory.VimTextObjects or LessonCategory.VimAdvanced)
        .OrderBy(l => l.Level).ToList();

    private string GetString(TomlTable table, string key, string defaultValue = "") => 
        table.TryGetValue(key, out var val) ? val?.ToString() ?? defaultValue : defaultValue;

    private string? GetOptionalString(TomlTable table, string key) => 
        table.TryGetValue(key, out var val) ? val?.ToString() : null;

    private long GetLong(TomlTable table, string key) => 
        table.TryGetValue(key, out var val) && val is long l ? l : 0;

    private double GetDouble(TomlTable table, string key) => 
        table.TryGetValue(key, out var val) ? Convert.ToDouble(val) : 0.0;

    private uint? GetOptionalUint(TomlTable table, string key) => 
        table.TryGetValue(key, out var val) ? (uint?)Convert.ToUInt32(val) : null;

    private List<string> GetStringList(TomlTable table, string key)
    {
        if (table.TryGetValue(key, out var val) && val is TomlArray arr)
            return arr.Select(i => i?.ToString() ?? "").ToList();
        return new List<string>();
    }

    private List<char> GetCharList(TomlTable table, string key)
    {
        if (table.TryGetValue(key, out var val) && val is TomlArray arr)
            return arr.Select(i => i?.ToString()?[0] ?? ' ').ToList();
        return new List<char>();
    }

    private (int, int)? GetTargetPosition(TomlTable table)
    {
        if (table.TryGetValue("target_position", out var val) && val is TomlArray arr && arr.Count == 2)
            return (Convert.ToInt32(arr[0]), Convert.ToInt32(arr[1]));
        return null;
    }

    private T ParseEnum<T>(string value) where T : struct
    {
        string normalized = value.Replace("_", "");
        if (Enum.TryParse<T>(normalized, true, out var result)) return result;
        return default;
    }
}
