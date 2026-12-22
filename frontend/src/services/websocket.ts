import { create } from 'zustand';

type MessageHandler = (message: any) => void;

interface WsMessage {
  type: string;
  payload?: any;
  timestamp?: string;
}

interface WebSocketState {
  ws: WebSocket | null;
  isConnected: boolean;
  reconnectAttempts: number;
  maxReconnectAttempts: number;
  handlers: Set<MessageHandler>;
  connect: () => void;
  disconnect: () => void;
  send: (type: string, payload?: any) => void;
  subscribe: (variableIds: string[]) => void;
  unsubscribe: (variableIds: string[]) => void;
  onMessage: (handler: MessageHandler) => () => void;
  reconnect: () => void;
}

const WS_URL = `ws://${window.location.host}/ws`;
const RECONNECT_INTERVAL = 3000;
const MAX_RECONNECT_ATTEMPTS = 10;

export const useWebSocket = create<WebSocketState>((set, get) => ({
  ws: null,
  isConnected: false,
  reconnectAttempts: 0,
  maxReconnectAttempts: MAX_RECONNECT_ATTEMPTS,
  handlers: new Set(),

  connect: () => {
    if (get().ws?.readyState === WebSocket.OPEN) return;

    try {
      const ws = new WebSocket(WS_URL);
      
      ws.onopen = () => {
        console.log('WebSocket connected');
        set({ isConnected: true, reconnectAttempts: 0, ws });
      };

      ws.onclose = () => {
        console.log('WebSocket disconnected');
        set({ isConnected: false, ws: null });
        
        const { reconnectAttempts, maxReconnectAttempts } = get();
        if (reconnectAttempts < maxReconnectAttempts) {
          setTimeout(() => {
            set({ reconnectAttempts: reconnectAttempts + 1 });
            get().reconnect();
          }, RECONNECT_INTERVAL);
        }
      };

      ws.onerror = (error) => {
        console.error('WebSocket error:', error);
      };

      ws.onmessage = (event) => {
        try {
          const message: WsMessage = JSON.parse(event.data);
          get().handlers.forEach((handler) => handler(message));
        } catch (e) {
          console.error('Failed to parse WebSocket message:', e);
        }
      };
    } catch (error) {
      console.error('Failed to create WebSocket:', error);
    }
  },

  disconnect: () => {
    const { ws } = get();
    if (ws) {
      ws.close();
      set({ ws: null, isConnected: false });
    }
  },

  send: (type: string, payload?: any) => {
    const { ws, isConnected } = get();
    if (ws && isConnected) {
      const message: WsMessage = {
        type,
        payload,
        timestamp: new Date().toISOString(),
      };
      ws.send(JSON.stringify(message));
    }
  },

  subscribe: (variableIds: string[]) => {
    get().send('subscribe', { variable_ids: variableIds });
  },

  unsubscribe: (variableIds: string[]) => {
    get().send('unsubscribe', { variable_ids: variableIds });
  },

  onMessage: (handler: MessageHandler) => {
    get().handlers.add(handler);
    return () => {
      get().handlers.delete(handler);
    };
  },

  reconnect: () => {
    get().connect();
  },
}));

export const getWebSocket = () => useWebSocket.getState();
