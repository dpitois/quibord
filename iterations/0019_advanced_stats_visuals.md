# Iteration 0019: Advanced Statistics and Visuals

## 📋 Objectives

Enhance the statistics view with visual data representations to help users identify their weaknesses and track progress over time.

## 🎯 Deliverable

A comprehensive statistics dashboard including:
- **Visual Error Heatmap**: A keyboard representation where keys are colored based on error frequency.
- **Activity Chart**: A bar chart showing practice time/sessions over the last 7 days.
- **Vim Mastery Section**: Detailed breakdown of Vim command usage and efficiency scores.
- **Historical Trends**: Improved WPM and Accuracy progression display.

## ✅ Technical Tasks

### 1. Implement Keyboard Heatmap Widget
Create a specialized version of `KeyboardWidget` that:
- Accepts a map of key error frequencies.
- Applies a color gradient (e.g., Green -> Yellow -> Red) based on error rates.
- Renders this "Heatmap Keyboard" in the statistics view.

### 2. Activity Bar Chart
Utilize Ratatui's `BarChart` widget to display session data:
- Aggregate duration or session count per day for the last 7 days.
- Apply theme-consistent colors to the bars.

### 3. Vim Mastery Analytics
Add logic to `StatsManager` to calculate:
- Top 5 most used Vim commands.
- "Vim Efficiency Score" based on the ratio of motions to total keystrokes.
- Total count of unique Vim commands learned.

### 4. Layout Update for `StatsView`
Reorganize `src/modes/stats_view.rs` to accommodate these new sections:
- Top: Overview (Overview cards)
- Middle-Left: QWERTY Progression & Activity Chart
- Middle-Right: Problematic Keys Heatmap
- Bottom: Vim Mastery & Last 7 Days summary

## 🎓 Acceptance Criteria

- [x] Statistics view displays a colored keyboard heatmap.
- [x] Activity for the last 7 days is rendered as a bar chart.
- [x] Vim command usage is listed and quantified.
- [x] Visual style matches the description in section 4.7 of `SPECS.md`.

**✅ Itération validée le 13/02/2026**

## 📝 Developer Notes

**Estimated Time:** 4-5 hours

**Data Handling:** Ensure that `StatsManager` can efficiently aggregate historical data without causing UI lag. Consider pre-calculating some metrics when a session is saved.
