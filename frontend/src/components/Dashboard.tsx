import React, { useEffect } from 'react';
import { useVariableStore, Tag } from '../stores/useVariableStore';
import { 
  Activity, 
  AlertTriangle, 
  TrendingUp, 
  Server,
  Thermometer,
  Gauge,
  Droplets,
  Zap
} from 'lucide-react';
import './Dashboard.css';

const Dashboard: React.FC = () => {
  const { tags, fetchTags } = useVariableStore();

  useEffect(() => {
    fetchTags();
  }, [fetchTags]);

  const getValueColor = (quality: string) => {
    switch (quality) {
      case 'Good': return '#22c55e';
      case 'Bad': return '#ef4444';
      case 'Uncertain': return '#f59e0b';
      default: return '#94a3b8';
    }
  };

  const formatValue = (tag: Tag) => {
    if (tag.value === null || tag.value === undefined) return '—';
    if (typeof tag.value === 'number') {
      return tag.value.toFixed(2);
    }
    if (typeof tag.value === 'boolean') {
      return tag.value ? 'TRUE' : 'FALSE';
    }
    return String(tag.value);
  };

  const getWidgetIcon = (name: string) => {
    const lower = name.toLowerCase();
    if (lower.includes('temp')) return <Thermometer size={24} />;
    if (lower.includes('press')) return <Gauge size={24} />;
    if (lower.includes('flow') || lower.includes('level')) return <Droplets size={24} />;
    if (lower.includes('speed') || lower.includes('motor')) return <Zap size={24} />;
    if (lower.includes('run') || lower.includes('system')) return <Activity size={24} />;
    return <Activity size={24} />;
  };

  const displayTags = Array.from(tags.values());

  return (
    <div className="dashboard">
      <div className="stats-grid">
        <div className="stat-card">
          <div className="stat-icon" style={{ background: 'rgba(0, 217, 255, 0.1)' }}>
            <Activity size={24} style={{ color: '#00d9ff' }} />
          </div>
          <div className="stat-content">
            <span className="stat-value">{tags.size}</span>
            <span className="stat-label">Active Tags</span>
          </div>
        </div>

        <div className="stat-card">
          <div className="stat-icon" style={{ background: 'rgba(34, 197, 94, 0.1)' }}>
            <AlertTriangle size={24} style={{ color: '#22c55e' }} />
          </div>
          <div className="stat-content">
            <span className="stat-value" style={{ color: '#22c55e' }}>
              0
            </span>
            <span className="stat-label">Unacknowledged Alarms</span>
          </div>
        </div>

        <div className="stat-card">
          <div className="stat-icon" style={{ background: 'rgba(0, 255, 136, 0.1)' }}>
            <TrendingUp size={24} style={{ color: '#00ff88' }} />
          </div>
          <div className="stat-content">
            <span className="stat-value">{tags.size}</span>
            <span className="stat-label">Total Tags</span>
          </div>
        </div>

        <div className="stat-card">
          <div className="stat-icon" style={{ background: 'rgba(168, 85, 247, 0.1)' }}>
            <Server size={24} style={{ color: '#a855f7' }} />
          </div>
          <div className="stat-content">
            <span className="stat-value">1</span>
            <span className="stat-label">Connected Devices</span>
          </div>
        </div>
      </div>

      <div className="dashboard-grid">
        <div className="panel process-values">
          <div className="panel-header">
            <h2>Process Values</h2>
            <span className="live-indicator">
              <span className="live-dot"></span>
              LIVE
            </span>
          </div>
          <div className="values-grid">
            {displayTags.map((tag) => (
              <div key={tag.id} className="value-card">
                <div className="value-header">
                  {getWidgetIcon(tag.name)}
                  <span className="value-name">{tag.name}</span>
                </div>
                <div className="value-display">
                  <span 
                    className="value-number"
                    style={{ color: getValueColor(tag.quality) }}
                  >
                    {formatValue(tag)}
                  </span>
                  <span className="value-unit">
                    {tag.engineering_unit || ''}
                  </span>
                </div>
                <div className="value-footer">
                  <span className={`quality-badge ${tag.quality.toLowerCase()}`}>
                    {tag.quality}
                  </span>
                  <span className="last-update">
                    {new Date(tag.timestamp).toLocaleTimeString()}
                  </span>
                </div>
              </div>
            ))}
          </div>
        </div>

        <div className="panel system-overview">
          <div className="panel-header">
            <h2>System Overview</h2>
          </div>
          <div className="system-diagram">
            <div className="diagram-node tank">
              <div className="tank-visual">
                <div className="tank-fill" style={{ height: '60%' }}></div>
              </div>
              <span>Tank 1</span>
            </div>
            <div className="diagram-connection">
              <svg width="100%" height="20">
                <line x1="0" y1="10" x2="100%" y2="10" stroke="#00d9ff" strokeWidth="2" strokeDasharray="5,5" />
              </svg>
              <span className="flow-indicator">Flow</span>
            </div>
            <div className="diagram-node tank">
              <div className="tank-visual">
                <div className="tank-fill" style={{ height: '45%' }}></div>
              </div>
              <span>Tank 2</span>
            </div>
          </div>
        </div>

        <div className="panel alarm-summary">
          <div className="panel-header">
            <h2>Alarm Summary</h2>
          </div>
          <div className="alarm-list">
            <div className="alarm-item info">
              <Zap size={16} />
              <span>System is operational</span>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
};

export default Dashboard;