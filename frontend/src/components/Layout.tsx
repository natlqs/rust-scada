import React from 'react';
import Dashboard from './Dashboard';
import { 
  LayoutDashboard, 
  Activity, 
  Bell, 
  TrendingUp,
  Menu,
  X
} from 'lucide-react';
import { useState } from 'react';
import './Layout.css';

const Layout: React.FC = () => {
  const [sidebarOpen, setSidebarOpen] = useState(true);

  return (
    <div className={`layout ${sidebarOpen ? '' : 'sidebar-collapsed'}`}>
      <aside className="sidebar">
        <div className="sidebar-header">
          <div className="logo">
            <Activity size={28} className="logo-icon" />
            {sidebarOpen && <span className="logo-text">RustSCADA</span>}
          </div>
          <button 
            className="sidebar-toggle"
            onClick={() => setSidebarOpen(!sidebarOpen)}
          >
            {sidebarOpen ? <X size={20} /> : <Menu size={20} />}
          </button>
        </div>

        <nav className="sidebar-nav">
          <div className="nav-item active">
            <LayoutDashboard size={20} />
            {sidebarOpen && <span>Dashboard</span>}
          </div>
        </nav>
      </aside>

      <main className="main-content">
        <header className="top-bar">
          <h1>Dashboard</h1>
          <div className="header-status">
            <span className="status-indicator online"></span>
            <span>System Online</span>
          </div>
        </header>
        <div className="content-area">
          <Dashboard />
        </div>
      </main>
    </div>
  );
};

export default Layout;