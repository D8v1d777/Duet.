import { useState, useCallback, useMemo } from "react";
import { invoke } from "@tauri-apps/api/core";
import type {
  FilterOperator,
  FilterField,
  FilterLogic,
  FilterCondition,
  FilterGroup,
  FilterPreset,
} from "../types/ipc";

// Re-export types for consumers
export type {
  FilterOperator,
  FilterField,
  FilterLogic,
  FilterCondition,
  FilterGroup,
  FilterPreset,
};

const OPERATORS: { value: FilterOperator; label: string; fields: FilterField[]; requiresValue: boolean; requiresSecondValue: boolean }[] = [
  { value: "eq", label: "=", fields: ["level", "message", "timestamp"], requiresValue: true, requiresSecondValue: false },
  { value: "ne", label: "!=", fields: ["level", "message", "timestamp"], requiresValue: true, requiresSecondValue: false },
  { value: "contains", label: "contains", fields: ["level", "message", "timestamp"], requiresValue: true, requiresSecondValue: false },
  { value: "starts_with", label: "starts with", fields: ["message", "timestamp"], requiresValue: true, requiresSecondValue: false },
  { value: "ends_with", label: "ends with", fields: ["message", "timestamp"], requiresValue: true, requiresSecondValue: false },
  { value: "regex", label: "matches regex", fields: ["level", "message", "timestamp"], requiresValue: true, requiresSecondValue: false },
  { value: "gt", label: ">", fields: ["timestamp"], requiresValue: true, requiresSecondValue: false },
  { value: "lt", label: "<", fields: ["timestamp"], requiresValue: true, requiresSecondValue: false },
  { value: "gte", label: ">=", fields: ["timestamp"], requiresValue: true, requiresSecondValue: false },
  { value: "lte", label: "<=", fields: ["timestamp"], requiresValue: true, requiresSecondValue: false },
  { value: "between", label: "between", fields: ["timestamp"], requiresValue: true, requiresSecondValue: true },
  { value: "exists", label: "exists", fields: ["level", "message", "timestamp"], requiresValue: false, requiresSecondValue: false },
  { value: "not_exists", label: "not exists", fields: ["level", "message", "timestamp"], requiresValue: false, requiresSecondValue: false },
];

const LOGIC_OPERATORS: { value: FilterLogic; label: string }[] = [
  { value: "and", label: "AND" },
  { value: "or", label: "OR" },
];

function generateId(): string {
  return Math.random().toString(36).substring(2, 11);
}

function createEmptyCondition(field: FilterField = "level"): FilterCondition {
  return {
    id: generateId(),
    field,
    operator: "contains",
    value: "",
    value2: undefined,
  };
}

function createEmptyGroup(): FilterGroup {
  return {
    id: generateId(),
    logic: "and",
    conditions: [createEmptyCondition()],
    groups: [],
  };
}

type FilterAction =
  | { type: "add_condition" }
  | { type: "remove_condition" }
  | { type: "add_group" }
  | { type: "remove_group" }
  | { type: "update_logic"; logic: FilterLogic }
  | { type: "update_condition"; updates: Partial<FilterCondition> };

// Recursive function to update filter groups
function updateGroupRecursive(
  group: FilterGroup,
  targetGroupId: string | null,
  targetConditionId: string | null,
  action: FilterAction
): FilterGroup {
  // If we're at the target group
  if (targetGroupId && group.id === targetGroupId) {
    const newGroup = { ...group, conditions: [...group.conditions], groups: [...group.groups] };

    switch (action.type) {
      case "add_condition":
        newGroup.conditions.push(createEmptyCondition());
        break;
      case "remove_condition":
        if (targetConditionId) {
          newGroup.conditions = newGroup.conditions.filter(c => c.id !== targetConditionId);
        }
        break;
      case "add_group":
        newGroup.groups.push(createEmptyGroup());
        break;
      case "update_logic":
        newGroup.logic = action.logic;
        break;
      case "update_condition":
        if (targetConditionId) {
          const condIndex = newGroup.conditions.findIndex(c => c.id === targetConditionId);
          if (condIndex >= 0) {
            newGroup.conditions[condIndex] = { ...newGroup.conditions[condIndex], ...action.updates };
          }
        }
        break;
      case "remove_group":
        // Handled below
        break;
    }

    return newGroup;
  }

  // Recurse into subgroups
  const newGroups = group.groups.map(subGroup =>
    updateGroupRecursive(subGroup, targetGroupId, targetConditionId, action)
  );

  // Check if we're removing a group
  if (action.type === "remove_group" && targetGroupId) {
    const filteredGroups = newGroups.filter(g => g.id !== targetGroupId);
    return { ...group, groups: filteredGroups };
  }

  return { ...group, groups: newGroups };
}

interface FilterBuilderProps {
  sourceId: number | null;
  availableFields: string[];
  onFilterChange: (filter: FilterGroup) => void;
  initialFilter?: FilterGroup;
  onSavePreset?: (name: string, filter: FilterGroup) => Promise<void>;
  onLoadPreset?: (preset: FilterPreset) => void;
  presets?: FilterPreset[];
}

export function FilterBuilder({
  sourceId: _sourceId,
  availableFields,
  onFilterChange,
  initialFilter,
  onSavePreset,
  onLoadPreset,
  presets = [],
}: FilterBuilderProps) {
  const [filter, setFilter] = useState<FilterGroup>(initialFilter || createEmptyGroup());
  const [showPresets, setShowPresets] = useState(false);
  const [newPresetName, setNewPresetName] = useState("");

  // Notify parent of filter changes
  useMemo(() => {
    onFilterChange(filter);
  }, [filter, onFilterChange]);

  const updateCondition = useCallback((groupId: string, conditionId: string, updates: Partial<FilterCondition>) => {
    setFilter(prev => updateGroupRecursive(prev, groupId, conditionId, { type: "update_condition", updates }));
  }, []);

  const addCondition = useCallback((groupId: string) => {
    setFilter(prev => updateGroupRecursive(prev, groupId, null, { type: "add_condition" }));
  }, []);

  const removeCondition = useCallback((groupId: string, conditionId: string) => {
    setFilter(prev => updateGroupRecursive(prev, groupId, conditionId, { type: "remove_condition" }));
  }, []);

  const addGroup = useCallback((parentGroupId: string) => {
    setFilter(prev => updateGroupRecursive(prev, parentGroupId, null, { type: "add_group" }));
  }, []);

  const removeGroup = useCallback((groupId: string) => {
    setFilter(prev => {
      if (prev.id === groupId) {
        return createEmptyGroup();
      }
      return updateGroupRecursive(prev, null, groupId, { type: "remove_group" });
    });
  }, []);

  const updateLogic = useCallback((groupId: string, logic: FilterLogic) => {
    setFilter(prev => updateGroupRecursive(prev, groupId, null, { type: "update_logic", logic }));
  }, []);

  const handleSavePreset = async () => {
    if (!newPresetName.trim() || !onSavePreset) return;
    await onSavePreset(newPresetName.trim(), filter);
    setNewPresetName("");
    setShowPresets(false);
  };

  const handleLoadPreset = (preset: FilterPreset) => {
    // Convert ipc.ts FilterPreset (with expr) to FilterGroup for the UI
    // For now, just create an empty group since we don't have a parser for expr
    setFilter(createEmptyGroup());
    onLoadPreset?.(preset);
    setShowPresets(false);
  };

  const handleDeletePreset = async (presetId: string) => {
    await invoke("filter_delete_preset", { presetId });
    // Reload presets would be needed here
  };

  return (
    <div className="filter-builder bg-[var(--color-bg-elevated)] border border-[var(--color-border)] rounded-[var(--radius-md)] p-3">
      {/* Toolbar */}
      <div className="flex items-center gap-2 mb-3 flex-wrap">
        <div className="flex items-center gap-1">
          <span className="text-xs text-[var(--color-fg-muted)] uppercase tracking-wide">Filter</span>
          <select
            value={filter.logic}
            onChange={(e) => updateLogic(filter.id, e.target.value as FilterLogic)}
            className="px-2 py-1 text-xs bg-[var(--color-bg)] border border-[var(--color-border)] rounded-[var(--radius-sm)] text-[var(--color-fg)] focus:border-[var(--color-border-focus)] focus:outline-none"
            aria-label="Filter logic"
          >
            {LOGIC_OPERATORS.map(opt => (
              <option key={opt.value} value={opt.value}>{opt.label}</option>
            ))}
          </select>
        </div>

        <div className="flex items-center gap-1 ml-auto">
          <button
            onClick={() => addGroup(filter.id)}
            className="px-2 py-1 text-xs bg-[var(--color-bg)] border border-[var(--color-border)] rounded-[var(--radius-sm)] text-[var(--color-fg)] hover:bg-[var(--color-bg-hover)] transition-colors"
            aria-label="Add group"
          >
            + Group
          </button>
          <button
            onClick={() => addCondition(filter.id)}
            className="px-2 py-1 text-xs bg-[var(--color-accent)] text-black hover:opacity-90 rounded-[var(--radius-sm)] transition-opacity"
            aria-label="Add condition"
          >
            + Condition
          </button>
        </div>
      </div>

      {/* Filter Tree */}
      <FilterGroupRenderer
        group={filter}
        availableFields={availableFields}
        onUpdateCondition={updateCondition}
        onAddCondition={addCondition}
        onRemoveCondition={removeCondition}
        onAddGroup={addGroup}
        onRemoveGroup={removeGroup}
        onUpdateLogic={updateLogic}
        isRoot={true}
      />

      {/* Presets */}
      {presets.length > 0 && (
        <div className="mt-3 pt-3 border-t border-[var(--color-border)]">
          <div className="flex items-center gap-2 mb-2">
            <span className="text-xs text-[var(--color-fg-muted)] uppercase tracking-wide">Presets</span>
            <button
              onClick={() => setShowPresets(!showPresets)}
              className="px-2 py-1 text-xs bg-[var(--color-bg)] border border-[var(--color-border)] rounded-[var(--radius-sm)] text-[var(--color-fg)] hover:bg-[var(--color-bg-hover)] transition-colors"
            >
              {showPresets ? "Hide" : "Show"}
            </button>
          </div>

          {showPresets && (
            <div className="space-y-2">
              <div className="flex gap-2">
                <input
                  type="text"
                  value={newPresetName}
                  onChange={(e) => setNewPresetName(e.target.value)}
                  placeholder="Preset name..."
                  className="flex-1 px-2 py-1 text-sm bg-[var(--color-bg)] border border-[var(--color-border)] rounded-[var(--radius-sm)] text-[var(--color-fg)] focus:border-[var(--color-border-focus)] focus:outline-none"
                />
                <button
                  onClick={handleSavePreset}
                  disabled={!newPresetName.trim()}
                  className="px-3 py-1 text-sm bg-[var(--color-accent)] text-black font-medium rounded-[var(--radius-sm)] hover:opacity-90 transition-opacity disabled:opacity-50 disabled:cursor-not-allowed"
                >
                  Save
                </button>
              </div>
              <div className="max-h-48 overflow-y-auto space-y-1">
                {presets.map(preset => (
                  <div
                    key={preset.id}
                    className="flex items-center gap-2 p-2 bg-[var(--color-bg)] border border-[var(--color-border)] rounded-[var(--radius-sm)]"
                  >
                    <span className="flex-1 text-sm font-medium truncate">{preset.name}</span>
                    <span className="text-xs text-[var(--color-fg-muted)]">
                      {new Date(preset.createdAt).toLocaleDateString()}
                    </span>
                    <button
                      onClick={() => handleLoadPreset(preset)}
                      className="px-2 py-1 text-xs bg-[var(--color-bg-hover)] border border-[var(--color-border)] rounded-[var(--radius-sm)] text-[var(--color-fg)] hover:bg-[var(--color-bg-hover)] transition-colors"
                    >
                      Load
                    </button>
                    <button
                      onClick={() => handleDeletePreset(preset.id)}
                      className="px-2 py-1 text-xs text-[var(--color-level-error)] hover:bg-[var(--color-level-error)]/10 rounded-[var(--radius-sm)] transition-colors"
                    >
                      Delete
                    </button>
                  </div>
                ))}
              </div>
            </div>
          )}
        </div>
      )}
    </div>
  );
}

function FilterGroupRenderer({
  group,
  availableFields,
  onUpdateCondition,
  onAddCondition,
  onRemoveCondition,
  onAddGroup,
  onRemoveGroup,
  onUpdateLogic,
  isRoot = false,
}: {
  group: FilterGroup;
  availableFields: string[];
  onUpdateCondition: (groupId: string, conditionId: string, updates: Partial<FilterCondition>) => void;
  onAddCondition: (groupId: string) => void;
  onRemoveCondition: (groupId: string, conditionId: string) => void;
  onAddGroup: (groupId: string) => void;
  onRemoveGroup: (groupId: string) => void;
  onUpdateLogic: (groupId: string, logic: FilterLogic) => void;
  isRoot: boolean;
}) {
  const allFields = useMemo(() => [
    "level",
    "message",
    "timestamp",
    ...availableFields.map(f => `field:${f}`),
  ], [availableFields]) as FilterField[];

  return (
    <div
      className={`filter-group ${isRoot ? "" : "ml-4 pl-3 border-l-2 border-[var(--color-border)]"}`}
      data-group-id={group.id}
    >
      {!isRoot && (
        <div className="flex items-center gap-2 mb-2">
          <select
            value={group.logic}
            onChange={(e) => onUpdateLogic(group.id, e.target.value as FilterLogic)}
            className="px-2 py-1 text-xs bg-[var(--color-bg)] border border-[var(--color-border)] rounded-[var(--radius-sm)] text-[var(--color-fg)] focus:border-[var(--color-border-focus)] focus:outline-none w-auto"
            aria-label="Group logic"
          >
            {LOGIC_OPERATORS.map(opt => (
              <option key={opt.value} value={opt.value}>{opt.label}</option>
            ))}
          </select>
          <button
            onClick={() => onAddGroup(group.id)}
            className="px-2 py-1 text-xs bg-[var(--color-bg)] border border-[var(--color-border)] rounded-[var(--radius-sm)] text-[var(--color-fg)] hover:bg-[var(--color-bg-hover)] transition-colors"
            aria-label="Add subgroup"
          >
            + Group
          </button>
          <button
            onClick={() => onAddCondition(group.id)}
            className="px-2 py-1 text-xs bg-[var(--color-accent)] text-black hover:opacity-90 rounded-[var(--radius-sm)] transition-opacity"
            aria-label="Add condition"
          >
            + Condition
          </button>
          {!isRoot && (
            <button
              onClick={() => onRemoveGroup(group.id)}
              className="px-2 py-1 text-xs text-[var(--color-level-error)] hover:bg-[var(--color-level-error)]/10 rounded-[var(--radius-sm)] transition-colors"
              aria-label="Remove group"
            >
              Remove
            </button>
          )}
        </div>
      )}

      {group.conditions.map(condition => (
        <FilterConditionRenderer
          key={condition.id}
          condition={condition}
          groupId={group.id}
          availableFields={allFields}
          onUpdate={onUpdateCondition}
          onRemove={onRemoveCondition}
        />
      ))}

      {group.groups.map(subGroup => (
        <FilterGroupRenderer
          key={subGroup.id}
          group={subGroup}
          availableFields={availableFields}
          onUpdateCondition={onUpdateCondition}
          onAddCondition={onAddCondition}
          onRemoveCondition={onRemoveCondition}
          onAddGroup={onAddGroup}
          onRemoveGroup={onRemoveGroup}
          onUpdateLogic={onUpdateLogic}
          isRoot={false}
        />
      ))}
    </div>
  );
}

function FilterConditionRenderer({
  condition,
  groupId,
  availableFields,
  onUpdate,
  onRemove,
}: {
  condition: FilterCondition;
  groupId: string;
  availableFields: FilterField[];
  onUpdate: (groupId: string, conditionId: string, updates: Partial<FilterCondition>) => void;
  onRemove: (groupId: string, conditionId: string) => void;
}) {
  const validOperators = OPERATORS.filter(op =>
    condition.field.startsWith("field:") || op.fields.includes(condition.field)
  );

  return (
    <div className="filter-condition flex items-center gap-2 mb-2 flex-wrap" data-condition-id={condition.id}>
      <select
        value={condition.field}
        onChange={(e) => onUpdate(groupId, condition.id, { field: e.target.value as FilterField, operator: "contains", value: "", value2: undefined })}
        className="px-2 py-1 text-sm bg-[var(--color-bg)] border border-[var(--color-border)] rounded-[var(--radius-sm)] text-[var(--color-fg)] focus:border-[var(--color-border-focus)] focus:outline-none min-w-[120px]"
        aria-label="Field"
      >
        {availableFields.map(field => (
          <option key={field} value={field}>
            {field.startsWith("field:") ? `📋 ${field.slice(6)}` : `🔑 ${field}`}
          </option>
        ))}
      </select>

      <select
        value={condition.operator}
        onChange={(e) => onUpdate(groupId, condition.id, { operator: e.target.value as FilterOperator })}
        className="px-2 py-1 text-sm bg-[var(--color-bg)] border border-[var(--color-border)] rounded-[var(--radius-sm)] text-[var(--color-fg)] focus:border-[var(--color-border-focus)] focus:outline-none w-auto"
        aria-label="Operator"
      >
        {validOperators.map(op => (
          <option key={op.value} value={op.value}>{op.label}</option>
        ))}
      </select>

      {validOperators.find(op => op.value === condition.operator)?.requiresValue && (
        <input
          type="text"
          value={condition.value}
          onChange={(e) => onUpdate(groupId, condition.id, { value: e.target.value })}
          placeholder="Value..."
          className="flex-1 min-w-[150px] px-2 py-1 text-sm bg-[var(--color-bg)] border border-[var(--color-border)] rounded-[var(--radius-sm)] text-[var(--color-fg)] focus:border-[var(--color-border-focus)] focus:outline-none font-mono"
          aria-label="Value"
        />
      )}

      {validOperators.find(op => op.value === condition.operator)?.requiresSecondValue && (
        <span className="text-[var(--color-fg-muted)] px-1">and</span>
      )}

      {validOperators.find(op => op.value === condition.operator)?.requiresSecondValue && (
        <input
          type="text"
          value={condition.value2 || ""}
          onChange={(e) => onUpdate(groupId, condition.id, { value2: e.target.value })}
          placeholder="Value..."
          className="flex-1 min-w-[150px] px-2 py-1 text-sm bg-[var(--color-bg)] border border-[var(--color-border)] rounded-[var(--radius-sm)] text-[var(--color-fg)] focus:border-[var(--color-border-focus)] focus:outline-none font-mono"
          aria-label="Second value"
        />
      )}

      <button
        onClick={() => onRemove(groupId, condition.id)}
        className="p-1 text-[var(--color-level-error)] hover:bg-[var(--color-level-error)]/10 rounded-[var(--radius-sm)] transition-colors"
        aria-label="Remove condition"
      >
        <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
        </svg>
      </button>
    </div>
  );
}

export function filterToString(filter: FilterGroup): string {
  function groupToString(g: FilterGroup): string {
    const parts: string[] = [];

    for (const cond of g.conditions) {
      const op = OPERATORS.find(o => o.value === cond.operator);
      if (!op) continue;

      let condStr = "";
      if (op.requiresSecondValue) {
        condStr = `${cond.field} ${op.label} ${cond.value} and ${cond.value2}`;
      } else if (op.requiresValue) {
        condStr = `${cond.field} ${op.label} "${cond.value}"`;
      } else {
        condStr = `${cond.field} ${op.label}`;
      }
      parts.push(condStr);
    }

    for (const subGroup of g.groups) {
      parts.push(`(${groupToString(subGroup)})`);
    }

    return parts.join(` ${g.logic.toUpperCase()} `);
  }

  return groupToString(filter);
}

export function parseFilterString(_str: string): FilterGroup {
  // Simple parser for filter strings - can be extended
  return createEmptyGroup();
}