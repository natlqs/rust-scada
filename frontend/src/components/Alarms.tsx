import React, { useEffect } from 'react';
import { useAlarmStore } from '../stores/useAlarmStore';
import { useAuthStore } from '../stores/useAuthStore';
import { AlertTriangle, CheckCircle, Clock, Filter } from 'lucide-react';
import './Alarms.css';

const Alarms: React.FC = () => {
  const { activeAlarms, unacknowledgedCount, fetchActiveAlarms, acknowledgeAlarm, acknowledgeAll } = useAlarmStore();
  const { user } = useAuthStore();

  useEffect(() => {
    fetchActiveAlarms();
    const interval = setInterval(fetchActiveAlarms, 5000);
    return () => clearInterval(interval);
  }, [fetchActiveAlarms]);

  const alarms = Array.from(activeAlarms.values());

  const handleAcknowledge = async (alarmId: string) => {
    if (user) {
      await acknowledgeAlarm(alarmId, user.user_id);
    }
  };

  const handleAcknowledgeAll = async () => {
    if (user) {
      await acknowledgeAll(user.user_id);
    }
  };

  const getPriorityColor = (priority: number) => {
    if (priority <= 2) return '#ef4444';
    if (priority <= 5) return '#f59e0b';
    return '#3b82f6';
  };

  const getStateIcon = (state: string) => {
    switch (state) {
      case 'ACTIVE_UNACK':
        return <AlertTriangle size={18} />;
      case 'ACTIVE_ACK':
        return <Clock size={18} />;
      default:
        return <CheckCircle size={18} />;
    }
  };

  const getStateClass = (state: string) => {
    switch (state) {
      case 'ACTIVE_UNACK':
        return 'unacknowledged';
      case 'ACTIVE_ACK':
        return 'acknowledged';
      default:
        return 'inactive';
    }
  };

  return (
    <div className="alarms-page">
      <div className="alarms-header">
        <div className="alarms-summary">
          <div className="summary-card critical">
            <AlertTriangle size={20} />
            <div className="summary-content">
              <span className="summary-value">{unacknowledgedCount}</span>
              <span className="summary-label">Unacknowledged</span>
            </div>
          </div>
          <div className="summary-card">
            <Clock size={20} />
            <div className="summary-content">
              <span className="summary-value">{alarms.filter(a => a.state !== 'INACTIVE').length}</span>
              <span className="summary-label">Active</span>
            </div>
          </div>
        </div>

        <div className="alarms-actions">
          <button className="filter-btn">
            <Filter size={18} />
            Filter
          </button>
          <button 
            className="ack-all-btn" 
            onClick={handleAcknowledgeAll}
            disabled={unacknowledgedCount === 0}
          >
            <CheckCircle size={18} />
            Acknowledge All
          </button>
        </div>
      </div>

      <div className="alarms-list">
        {alarms.length === 0 ? (
          <div className="no-alarms">
            <CheckCircle size={48} />
            <h3>No Active Alarms</h3>
            <p>All systems are operating normally</p>
          </div>
        ) : (
          alarms.map((alarm) => (
            <div key={alarm.alarm_id} className={`alarm-card ${getStateClass(alarm.state)}`}>
              <div className="alarm-indicator" style={{ backgroundColor: getPriorityColor(1) }}></div>
              
              <div className="alarm-icon">
                {getStateIcon(alarm.state)}
              </div>

              <div className="alarm-content">
                <div className="alarm-header">
                  <h3>{alarm.alarm_id.replace(/_/g, ' ').replace(/\b\w/g, l => l.toUpperCase())}</h3>
                  <span className={`alarm-state ${alarm.state.toLowerCase().replace('_', '-')}`}>
                    {alarm.state.replace('_', ' ')}
                  </span>
                </div>
                
                <div className="alarm-details">
                  <span className="alarm-value">
                    Value: <strong>{alarm.value.toFixed(2)}</strong>
                  </span>
                  <span className="alarm-time">
                    <Clock size={14} />
                    {new Date(alarm.timestamp).toLocaleString()}
                  </span>
                </div>
              </div>

              <div className="alarm-actions">
                {alarm.state === 'ACTIVE_UNACK' && (
                  <button 
                    className="ack-btn"
                    onClick={() => handleAcknowledge(alarm.alarm_id)}
                  >
                    <CheckCircle size={16} />
                    Acknowledge
                  </button>
                )}
              </div>
            </div>
          ))
        )}
      </div>
    </div>
  );
};

export default Alarms;
