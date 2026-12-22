import React, { useEffect, useState } from 'react';
import { Chart as ChartJS, CategoryScale, LinearScale, PointElement, LineElement, Title, Tooltip, Legend, Filler } from 'chart.js';
import { Line } from 'react-chartjs-2';
import { useVariableStore } from '../stores/useVariableStore';
import { TrendingUp, Download, Calendar, Filter } from 'lucide-react';
import './Trends.css';

ChartJS.register(CategoryScale, LinearScale, PointElement, LineElement, Title, Tooltip, Legend, Filler);

interface TrendData {
  timestamp: string;
  variable_id: string;
  value: number;
}

const Trends: React.FC = () => {
  const { variables } = useVariableStore();
  const [selectedVariables, setSelectedVariables] = useState<string[]>(['temp_tank_1', 'temp_tank_2']);
  const [timeRange, setTimeRange] = useState('1h');
  const [trendData, setTrendData] = useState<TrendData[]>([]);
  const [isLoading, setIsLoading] = useState(false);

  useEffect(() => {
    generateMockData();
  }, [selectedVariables, timeRange]);

  const generateMockData = () => {
    setIsLoading(true);
    const now = Date.now();
    const rangeMs = timeRange === '1h' ? 3600000 : timeRange === '6h' ? 21600000 : 86400000;
    const interval = timeRange === '1h' ? 60000 : timeRange === '6h' ? 300000 : 900000;
    const points = Math.floor(rangeMs / interval);
    
    const data: TrendData[] = [];
    
    selectedVariables.forEach(varId => {
      const variable = variables.get(varId);
      const baseValue = variable ? 
        (typeof variable.value === 'object' ? (variable.value as any).value || 0 : variable.value) || 50 : 
        50;
      
      for (let i = 0; i < points; i++) {
        const timestamp = new Date(now - (points - i) * interval).toISOString();
        const noise = (Math.random() - 0.5) * 10;
        const trend = Math.sin(i / 20) * 5;
        data.push({
          timestamp,
          variable_id: varId,
          value: baseValue + noise + trend,
        });
      }
    });

    setTrendData(data);
    setIsLoading(false);
  };

  const colors = ['#00d9ff', '#00ff88', '#a855f7', '#f59e0b', '#ef4444'];

  const chartData = {
    datasets: selectedVariables.map((varId, index) => {
      const variable = variables.get(varId);
      return {
        label: variable?.name || varId,
        data: trendData
          .filter(d => d.variable_id === varId)
          .map(d => ({
            x: new Date(d.timestamp).getTime(),
            y: d.value,
          })),
        borderColor: colors[index % colors.length],
        backgroundColor: `${colors[index % colors.length]}20`,
        fill: true,
        tension: 0.4,
        pointRadius: 0,
        pointHoverRadius: 4,
        borderWidth: 2,
      };
    }),
  };

  const options = {
    responsive: true,
    maintainAspectRatio: false,
    interaction: {
      mode: 'index' as const,
      intersect: false,
    },
    plugins: {
      legend: {
        position: 'top' as const,
        labels: {
          color: '#94a3b8',
          usePointStyle: true,
          padding: 20,
        },
      },
      tooltip: {
        backgroundColor: 'rgba(15, 23, 42, 0.9)',
        titleColor: '#ffffff',
        bodyColor: '#94a3b8',
        borderColor: 'rgba(0, 217, 255, 0.3)',
        borderWidth: 1,
        padding: 12,
        displayColors: true,
        callbacks: {
          title: (context: any) => {
            return new Date(context[0].parsed.x).toLocaleString();
          },
        },
      },
    },
    scales: {
      x: {
        type: 'linear' as const,
        display: true,
        title: {
          display: false,
        },
        ticks: {
          color: '#64748b',
          callback: (value: any) => {
            return new Date(value).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
          },
        },
        grid: {
          color: 'rgba(255, 255, 255, 0.05)',
        },
      },
      y: {
        display: true,
        title: {
          display: true,
          text: 'Value',
          color: '#64748b',
        },
        ticks: {
          color: '#64748b',
        },
        grid: {
          color: 'rgba(255, 255, 255, 0.05)',
        },
      },
    },
  };

  const handleExport = () => {
    const csv = ['Timestamp,' + selectedVariables.join(',')];
    const timestamps = [...new Set(trendData.map(d => d.timestamp))];
    
    timestamps.forEach(ts => {
      const row = [ts];
      selectedVariables.forEach(varId => {
        const point = trendData.find(d => d.timestamp === ts && d.variable_id === varId);
        row.push(point?.value.toFixed(2) || '');
      });
      csv.push(row.join(','));
    });

    const blob = new Blob([csv.join('\n')], { type: 'text/csv' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `trend_export_${new Date().toISOString()}.csv`;
    a.click();
  };

  return (
    <div className="trends-page">
      <div className="trends-header">
        <div className="trends-controls">
          <div className="time-range-selector">
            <button 
              className={`range-btn ${timeRange === '1h' ? 'active' : ''}`}
              onClick={() => setTimeRange('1h')}
            >
              1 Hour
            </button>
            <button 
              className={`range-btn ${timeRange === '6h' ? 'active' : ''}`}
              onClick={() => setTimeRange('6h')}
            >
              6 Hours
            </button>
            <button 
              className={`range-btn ${timeRange === '24h' ? 'active' : ''}`}
              onClick={() => setTimeRange('24h')}
            >
              24 Hours
            </button>
          </div>
        </div>

        <div className="trends-actions">
          <button className="export-btn" onClick={handleExport}>
            <Download size={18} />
            Export CSV
          </button>
        </div>
      </div>

      <div className="trend-chart-container">
        <div className="chart-header">
          <TrendingUp size={20} />
          <h2>Trend Chart</h2>
        </div>
        <div className="chart-wrapper">
          {isLoading ? (
            <div className="chart-loading">Loading...</div>
          ) : (
            <Line data={chartData} options={options} />
          )}
        </div>
      </div>

      <div className="variable-selector">
        <h3>Select Variables to Display</h3>
        <div className="variable-chips">
          {Array.from(variables.values()).map((variable, index) => (
            <button
              key={variable.id}
              className={`variable-chip ${selectedVariables.includes(variable.id) ? 'selected' : ''}`}
              onClick={() => {
                if (selectedVariables.includes(variable.id)) {
                  setSelectedVariables(selectedVariables.filter(id => id !== variable.id));
                } else if (selectedVariables.length < 5) {
                  setSelectedVariables([...selectedVariables, variable.id]);
                }
              }}
              style={{
                '--chip-color': colors[selectedVariables.indexOf(variable.id) % colors.length] || colors[index % colors.length],
              } as React.CSSProperties}
            >
              <span 
                className="chip-color"
                style={{ backgroundColor: colors[selectedVariables.indexOf(variable.id) % colors.length] || colors[index % colors.length] }}
              ></span>
              {variable.name}
            </button>
          ))}
        </div>
      </div>
    </div>
  );
};

export default Trends;
