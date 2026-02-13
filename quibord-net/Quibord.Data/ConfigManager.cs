using Quibord.Core.Models;
using Tomlyn;
using Tomlyn.Model;

namespace Quibord.Data;

public class AppConfig
{
    // General
    public string Theme { get; set; } = "Dracula";
    public string Language { get; set; } = "fr";
    public bool ShowKeyboard { get; set; } = true;
    public bool SoundEnabled { get; set; } = true;

    // Qwerty
    public uint TargetWpm { get; set; } = 60;
    public float MinAccuracy { get; set; } = 95.0f;
    public bool ShowAzertyOverlay { get; set; } = true;

    // Vim
    public bool ShowCheatsheet { get; set; } = true;
    public bool StrictMode { get; set; } = false;
}

public class ConfigManager
{
    private readonly string _configPath;
    public AppConfig Config { get; private set; } = new();

    public ConfigManager(string dataPath)
    {
        _configPath = Path.Combine(dataPath, "config.toml");
        Load();
    }

    public void Load()
    {
        if (!File.Exists(_configPath))
        {
            Save();
            return;
        }

        try
        {
            var tomlContent = File.ReadAllText(_configPath);
            var model = Toml.ToModel(tomlContent);
            
            // Replicating exactly the structure if possible, otherwise flat for now
            if (model.TryGetValue("theme", out var theme)) Config.Theme = theme.ToString() ?? "Dracula";
            if (model.TryGetValue("language", out var lang)) Config.Language = lang.ToString() ?? "fr";
            if (model.TryGetValue("show_keyboard", out var showKb)) Config.ShowKeyboard = Convert.ToBoolean(showKb);
            if (model.TryGetValue("sound_enabled", out var sound)) Config.SoundEnabled = Convert.ToBoolean(sound);
            
            if (model.TryGetValue("target_wpm", out var wpm)) Config.TargetWpm = Convert.ToUInt32(wpm);
            if (model.TryGetValue("min_accuracy", out var acc)) Config.MinAccuracy = Convert.ToSingle(acc);
            if (model.TryGetValue("show_azerty_overlay", out var azerty)) Config.ShowAzertyOverlay = Convert.ToBoolean(azerty);
            
            if (model.TryGetValue("show_cheatsheet", out var cheat)) Config.ShowCheatsheet = Convert.ToBoolean(cheat);
            if (model.TryGetValue("strict_mode", out var strict)) Config.StrictMode = Convert.ToBoolean(strict);
        }
        catch
        {
            Config = new AppConfig();
        }
    }

    public void Save()
    {
        var tomlTable = new TomlTable
        {
            ["theme"] = Config.Theme,
            ["language"] = Config.Language,
            ["show_keyboard"] = Config.ShowKeyboard,
            ["sound_enabled"] = Config.SoundEnabled,
            ["target_wpm"] = Config.TargetWpm,
            ["min_accuracy"] = Config.MinAccuracy,
            ["show_azerty_overlay"] = Config.ShowAzertyOverlay,
            ["show_cheatsheet"] = Config.ShowCheatsheet,
            ["strict_mode"] = Config.StrictMode
        };

        var tomlContent = Toml.FromModel(tomlTable);
        
        var dir = Path.GetDirectoryName(_configPath);
        if (!string.IsNullOrEmpty(dir) && !Directory.Exists(dir))
            Directory.CreateDirectory(dir);
            
        File.WriteAllText(_configPath, tomlContent);
    }

    public void ResetToDefaults()
    {
        Config = new AppConfig();
        Save();
    }
}
