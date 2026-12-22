import { create } from 'zustand';

export interface AlarmEvent {
  alarm_id: string;
  state: 'INACTIVE' | 'ACTIVE_UNACK' | 'ACTIVE_ACK';
  value: number;
  timestamp: string;
}

interface AlarmState {
  activeAlarms: Map<string, AlarmEvent>;
  alarmHistory: AlarmEvent[];
  unacknowledgedCount: number;
  isLoading: boolean;
  error: string | null;
  fetchActiveAlarms: () => Promise<void>;
  acknowledgeAlarm: (alarmId: string, userId: string) => Promise<boolean>;
  acknowledgeAll: (userId: string) => Promise<void>;
  updateAlarm: (alarmId: string, state: string, value: number, timestamp: string) => void;
}

export const useAlarmStore = create<AlarmState>((set, get) => ({
  activeAlarms: new Map(),
  alarmHistory: [],
  unacknowledgedCount: 0,
  isLoading: false,
  error: null,

  fetchActiveAlarms: async () => {
    set({ isLoading: true, error: null });
    try {
      const response = await fetch('/api/alarms/active');
      const data = await response.json();
      
      if (data.success) {
        const alarmsMap = new Map<string, AlarmEvent>();
        data.data.forEach((a: [string, string]) => {
          alarmsMap.set(a[0], {
            alarm_id: a[0],
            state: a[1] as any,
            value: 0,
            timestamp: new Date().toISOString(),
          });
        });
        
        const unackCount = Array.from(alarmsMap.values()).filter(
          (a) => a.state === 'ACTIVE_UNACK'
        ).length;
        
        set({ 
          activeAlarms: alarmsMap, 
          unacknowledgedCount: unackCount,
          isLoading: false 
        });
      } else {
        set({ error: data.error, isLoading: false });
      }
    } catch (error: any) {
      set({ error: error.message, isLoading: false });
    }
  },

  acknowledgeAlarm: async (alarmId: string, userId: string) => {
    try {
      const response = await fetch(`/api/alarms/${alarmId}/ack`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ user_id: userId }),
      });
      const data = await response.json();
      
      if (data.success) {
        const alarms = new Map(get().activeAlarms);
        const alarm = alarms.get(alarmId);
        if (alarm) {
          alarms.set(alarmId, { ...alarm, state: 'ACTIVE_ACK' });
          set({ 
            activeAlarms: alarms,
            unacknowledgedCount: get().unacknowledgedCount - 1,
          });
        }
        return true;
      }
      return false;
    } catch {
      return false;
    }
  },

  acknowledgeAll: async (userId: string) => {
    const { activeAlarms } = get();
    for (const [id, alarm] of activeAlarms) {
      if (alarm.state === 'ACTIVE_UNACK') {
        await get().acknowledgeAlarm(id, userId);
      }
    }
  },

  updateAlarm: (alarmId: string, state: string, value: number, timestamp: string) => {
    set((state) => {
      const alarms = new Map(state.activeAlarms);
      if (state === 'INACTIVE') {
        alarms.delete(alarmId);
      } else {
        alarms.set(alarmId, {
          alarm_id: alarmId,
          state: state as any,
          value,
          timestamp,
        });
      }
      return { activeAlarms: alarms };
    });
  },
}));
