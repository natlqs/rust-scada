import { create } from 'zustand';
import api from '../services/api';

// Define our Tag types (match our backend Rust types!
export interface Tag {
  id: string;
  name: string;
  description: string;
  data_type: 'BOOL' | 'BYTE' | 'SByte' | 'WORD' | 'INT' | 'DWORD' | 'DINT' | 'REAL' | 'LREAL' | 'STRING' | 'DateTime' | 'Blob';
  address: string;
  device_id: string;
  scan_rate_ms: number;
  enabled: boolean;
  read_only: boolean;
  value: any;
  quality: 'Good' | 'Uncertain' | 'Bad';
  timestamp: string;
  engineering_unit?: string;
  scale_min?: number;
  scale_max?: number;
  format?: string;
}

interface VariableState {
  tags: Map<string, Tag>;
  isLoading: boolean;
  error: string | null;
  fetchTags: () => Promise<void>;
  updateTag: (tag: Tag) => void;
  writeTag: (id: string, value: any) => Promise<boolean>;
}

export const useVariableStore = create<VariableState>((set, get) => {
  // Create EventSource for SSE
  let eventSource: EventSource | null = null;

  // Initialize SSE connection
  const initSSE = () => {
    if (eventSource) return;
    try {
      const es = new EventSource('/api/v1/events');
      eventSource = es;
      
      es.onmessage = (event) => {
        try {
          const data = JSON.parse(event.data);
          
          // Check if this is a tag update (has id, value, quality)
          if (data?.id && data?.value !== undefined) {
            const tag = get().tags.get(data.id);
            if (tag) {
              const updatedTag = {
                ...tag,
                value: data.value,
                quality: data.quality,
                timestamp: data.timestamp,
              };
              get().updateTag(updatedTag);
            }
          }
        } catch (e) {
          console.error('Error parsing SSE', e);
        }
      };
      
      es.onerror = (err) => {
        console.error('SSE Error', err);
      };
    } catch (e) {
      console.error('SSE Init Error', e);
    }
  };

  return {
    tags: new Map(),
    isLoading: false,
    error: null,

    fetchTags: async () => {
      set({ isLoading: true, error: null });
      try {
        const response = await api.get('/api/v1/tags');
        const tags = response.data;

        const tagsMap = new Map<string, Tag>();
        tags.forEach((v: Tag) => {
          tagsMap.set(v.id, v);
        });
        set({ tags: tagsMap, isLoading: false });
        
        // Connect to SSE after getting tags!
        initSSE();
      } catch (error: any) {
        set({ error: error?.message || 'Failed to fetch tags', isLoading: false });
      }
    },

    updateTag: (tag: Tag) => {
      set((state) => {
        const tags = new Map(state.tags);
        tags.set(tag.id, tag);
        return { tags };
      });
    },

    writeTag: async (id: string, value: any) => {
      try {
        const response = await api.post(`/api/v1/tags/${id}/write`, { value });
        return true;
      } catch {
        return false;
      }
    },
  };
});