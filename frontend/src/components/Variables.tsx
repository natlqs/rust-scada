import React, { useEffect, useState } from 'react';
import { useVariableStore, Tag } from '../stores/useVariableStore';
import { Search, RefreshCw, Edit2, Check, X, Wifi, WifiOff } from 'lucide-react';
import './Variables.css';

const Variables: React.FC = () => {
  const { tags, fetchTags, writeTag } = useVariableStore();
  const [searchTerm, setSearchTerm] = useState('');
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editValue, setEditValue] = useState('');

  useEffect(() => {
    fetchTags();
  }, [fetchTags]);

  const filteredVariables = Array.from(tags.values()).filter(
    (v) =>
      v.name.toLowerCase().includes(searchTerm.toLowerCase()) ||
      v.id.toLowerCase().includes(searchTerm.toLowerCase())
  );

  const handleEdit = (id: string, currentValue: any) => {
    setEditingId(id);
    if (typeof currentValue === 'number') {
      setEditValue(String(currentValue));
    } else if (typeof currentValue === 'boolean') {
      setEditValue(currentValue ? 'true' : 'false');
    } else {
      setEditValue(String(currentValue || ''));
    }
  };

  const handleSave = async (tag: Tag) => {
    let value: any = editValue;
    if (tag.data_type === 'BOOL') {
      value = editValue.toLowerCase() === 'true';
    } else if (tag.data_type === 'DINT' || tag.data_type === 'INT') {
      value = parseInt(editValue) || 0;
    } else if (tag.data_type === 'REAL' || tag.data_type === 'LREAL') {
      value = parseFloat(editValue) || 0;
    }
    await writeTag(tag.id, value);
    setEditingId(null);
  };

  const getQualityColor = (quality: string) => {
    switch (quality) {
      case 'Good': return '#22c55e';
      case 'Bad': return '#ef4444';
      case 'Uncertain': return '#f59e0b';
      default: return '#94a3b8';
    }
  };

  const formatValue = (tag: Tag) => {
    if (tag.value === null || tag.value === undefined) return '—';
    if (typeof tag.value === 'number') return tag.value.toFixed(2);
    if (typeof tag.value === 'boolean') return tag.value ? 'ON' : 'OFF';
    return String(tag.value);
  };

  return (
    <div className="variables-page">
      <div className="page-header">
        <div className="search-box">
          <Search size={18} />
          <input
            type="text"
            placeholder="Search tags..."
            value={searchTerm}
            onChange={(e) => setSearchTerm(e.target.value)}
          />
        </div>
        <button className="refresh-btn" onClick={() => fetchTags()}>
          <RefreshCw size={18} />
          Refresh
        </button>
      </div>

      <div className="variables-table-container">
        <table className="variables-table">
          <thead>
            <tr>
              <th>Name</th>
              <th>Address</th>
              <th>Type</th>
              <th>Value</th>
              <th>Quality</th>
              <th>Last Update</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {filteredVariables.map((tag) => (
              <tr key={tag.id} className={!tag.enabled ? 'disabled' : ''}>
                <td className="name-cell">
                  <div className="name-with-desc">
                    <span className="tag-name">{tag.name}</span>
                    {tag.description && <span className="tag-desc">{tag.description}</span>}
                  </div>
                </td>
                <td className="address-cell">{tag.address}</td>
                <td className="type-cell">
                  <span className={`type-badge ${tag.data_type.toLowerCase()}`}>
                    {tag.data_type}
                  </span>
                </td>
                <td className="value-cell">
                  {editingId === tag.id ? (
                    <div className="edit-input-group">
                      <input
                        type="text"
                        value={editValue}
                        onChange={(e) => setEditValue(e.target.value)}
                        autoFocus
                      />
                      <button onClick={() => handleSave(tag)} className="save-btn">
                        <Check size={16} />
                      </button>
                      <button onClick={() => setEditingId(null)} className="cancel-btn">
                        <X size={16} />
                      </button>
                    </div>
                  ) : (
                    <span
                      className="value-span"
                      style={{ color: getQualityColor(tag.quality) }}
                    >
                      {formatValue(tag)}
                      {tag.engineering_unit && <span className="unit"> {tag.engineering_unit}</span>}
                    </span>
                  )}
                </td>
                <td className="quality-cell">
                  <span
                    className={`quality-badge ${tag.quality.toLowerCase()}`}
                    style={{
                      backgroundColor: `${getQualityColor(tag.quality)}20`,
                      color: getQualityColor(tag.quality),
                      borderColor: `${getQualityColor(tag.quality)}40`
                    }}
                  >
                    {tag.quality}
                  </span>
                </td>
                <td className="time-cell">
                  {new Date(tag.timestamp).toLocaleTimeString()}
                </td>
                <td className="actions-cell">
                  {editingId !== tag.id && tag.enabled && (
                    <button
                      className="action-btn"
                      onClick={() => handleEdit(tag.id, tag.value)}
                    >
                      <Edit2 size={16} />
                    </button>
                  )}
                  {tag.enabled ? (
                    <Wifi size={16} className="status-icon connected" />
                  ) : (
                    <WifiOff size={16} className="status-icon disconnected" />
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="table-footer">
        <span>Showing {filteredVariables.length} of {tags.size} tags</span>
      </div>
    </div>
  );
};

export default Variables;