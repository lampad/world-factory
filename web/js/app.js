/**
 * World Factory - Main Application
 * Orchestrates all components and handles routing
 */

// API Configuration
const API_BASE = '/api';

// Global state
let currentWorldId = null;
let mapView = null;
let timeline = null;
let dashboard = null;
let figuresView = null;

// Initialize on DOM ready
document.addEventListener('DOMContentLoaded', () => {
    initializeComponents();
    loadWorlds();
    
    // Set up form handler
    setupCreateForm();
});

// Initialize UI components
function initializeComponents() {
    // Initialize map view
    mapView = new MapView('map-canvas');
    
    // Initialize timeline
    timeline = new Timeline('timeline-container');
    
    // Initialize dashboard
    dashboard = new Dashboard('dashboard-container');
    
    // Initialize figures view
    figuresView = new FiguresView('figures-container');
}

// World creation form
function setupCreateForm() {
    const form = document.getElementById('create-form');
    if (form) {
        form.addEventListener('submit', handleCreateWorld);
    }
}

async function handleCreateWorld(e) {
    e.preventDefault();
    
    const name = document.getElementById('world-name').value;
    const width = parseInt(document.getElementById('world-width').value);
    const height = parseInt(document.getElementById('world-height').value);
    const years = parseInt(document.getElementById('world-years').value);
    const seedInput = document.getElementById('world-seed').value;
    const seed = seedInput ? parseInt(seedInput) : undefined;
    
    const statusEl = document.getElementById('create-status');
    statusEl.innerHTML = '<p class="loading">Generating world...</p>';
    
    try {
        const response = await fetch(`${API_BASE}/worlds`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
                name,
                config: {
                    name,
                    dimensions: { width, height },
                    time: { pre_history_years: years },
                    seed
                }
            })
        });
        
        if (!response.ok) {
            const error = await response.json();
            throw new Error(error.error || 'Failed to create world');
        }
        
        const world = await response.json();
        statusEl.innerHTML = `<p class="success">World "${name}" created successfully!</p>`;
        
        // Clear form
        document.getElementById('world-name').value = '';
        document.getElementById('world-seed').value = '';
        
        // Refresh world list
        loadWorlds();
        
        // Navigate to the new world after a short delay
        setTimeout(() => loadWorld(world.id), 500);
    } catch (err) {
        statusEl.innerHTML = `<div class="error">Error: ${err.message}</div>`;
    }
}

// Load and display worlds list
async function loadWorlds() {
    const listEl = document.getElementById('worlds-list');
    if (!listEl) return;
    
    listEl.innerHTML = '<p class="loading">Loading worlds</p>';
    
    try {
        const response = await fetch(`${API_BASE}/worlds`);
        if (!response.ok) throw new Error('Failed to load worlds');
        
        const worlds = await response.json();
        
        if (!worlds || worlds.length === 0) {
            listEl.innerHTML = '<p style="color: #aaa;">No saved worlds yet. Create one above!</p>';
            return;
        }
        
        listEl.innerHTML = `
            <div class="worlds-grid">
                ${worlds.map(world => createWorldCard(world)).join('')}
            </div>
        `;
    } catch (err) {
        listEl.innerHTML = `<div class="error">Error: ${err.message}</div>`;
    }
}

function createWorldCard(world) {
    const createdDate = new Date(world.created_at).toLocaleDateString();
    const dimensions = world.config?.dimensions || { width: '?', height: '?' };
    
    return `
        <div class="world-card" onclick="loadWorld('${world.id}')">
            <h3>${escapeHtml(world.name)}</h3>
            <p>Year ${world.current_year}</p>
            <p>${dimensions.width}x${dimensions.height} regions</p>
            <div class="meta">
                <span>Created: ${createdDate}</span>
                <span>Seed: ${world.seed || 'Random'}</span>
            </div>
        </div>
    `;
}

// Load and display a specific world
async function loadWorld(id) {
    currentWorldId = id;
    
    const viewEl = document.getElementById('world-view');
    const nameEl = document.getElementById('view-world-name');
    
    if (!viewEl) return;
    
    // Show world view, hide list
    viewEl.style.display = 'block';
    document.getElementById('worlds-section').style.display = 'none';
    document.getElementById('create-section').style.display = 'none';
    
    try {
        // Load world metadata
        const response = await fetch(`${API_BASE}/worlds/${id}`);
        if (!response.ok) throw new Error('Failed to load world');
        
        const world = await response.json();
        nameEl.textContent = world.name;
        
        // Load map data
        await loadMap(id);
        
        // Load dashboard data
        await dashboard.loadWorld(id);
        
        // Load timeline
        await timeline.loadEvents(id);
        
        // Load figures
        if (figuresView) {
            await figuresView.loadFigures(id);
        }
        
        // Update legend
        updateMapLegend();
        
    } catch (err) {
        console.error('Error loading world:', err);
        alert('Error loading world: ' + err.message);
    }
}

// Load map data
async function loadMap(id) {
    try {
        const response = await fetch(`${API_BASE}/worlds/${id}/map`);
        if (!response.ok) throw new Error('Failed to load map');
        
        const mapData = await response.json();
        mapView.loadMapData(mapData);
        
        // Load settlements data for boundaries overlay
        await loadSettlements(id);
    } catch (err) {
        console.error('Map load error:', err);
    }
}

// Load settlements data for political boundaries
async function loadSettlements(id) {
    if (mapView) {
        await mapView.loadSettlementsData(id);
    }
}

// Map control handlers
function zoomIn() {
    if (mapView) mapView.zoomIn();
}

function zoomOut() {
    if (mapView) mapView.zoomOut();
}

function resetView() {
    if (mapView) mapView.resetView();
}

function toggleElevation() {
    if (mapView) {
        const showElevation = mapView.toggleElevation();
        document.getElementById('show-elevation').checked = showElevation;
    }
}

function toggleResources() {
    if (mapView) {
        const showResources = mapView.toggleResources();
        document.getElementById('show-resources').checked = showResources;
    }
}

function toggleBoundaries() {
    if (mapView) {
        const showBoundaries = mapView.toggleBoundaries();
        document.getElementById('show-boundaries').checked = showBoundaries;
    }
}

function updateMapLegend() {
    const legendEl = document.getElementById('map-legend');
    if (legendEl && mapView) {
        legendEl.innerHTML = mapView.generateLegend();
    }
}

// Tab management
function showTab(tabName) {
    // Update tab buttons
    document.querySelectorAll('.tab').forEach(t => {
        t.classList.remove('active');
        if (t.onclick && t.onclick.toString().includes(`'${tabName}'`)) {
            t.classList.add('active');
        }
    });
    
    // Update tab content
    document.querySelectorAll('.tab-content').forEach(t => {
        t.classList.remove('active');
    });
    
    const tabContent = document.getElementById(`tab-${tabName}`);
    if (tabContent) {
        tabContent.classList.add('active');
    }
    
    // Trigger resize for map when switching tabs
    if (tabName === 'map') {
        setTimeout(() => {
            if (mapView) mapView.resize();
        }, 10);
    }
}

// Hide world view and return to list
function hideWorldView() {
    document.getElementById('world-view').style.display = 'none';
    document.getElementById('worlds-section').style.display = 'block';
    document.getElementById('create-section').style.display = 'block';
    
    // Clean up
    currentWorldId = null;
    mapView.hideTooltip();
}

// Utility functions
function escapeHtml(text) {
    const div = document.createElement('div');
    div.textContent = text;
    return div.innerHTML;
}

// Handle browser back/forward
window.addEventListener('popstate', (e) => {
    if (e.state && e.state.worldId) {
        loadWorld(e.state.worldId);
    } else {
        hideWorldView();
    }
});

// Export for global access
window.loadWorlds = loadWorlds;
window.loadWorld = loadWorld;
window.hideWorldView = hideWorldView;
window.showTab = showTab;
window.zoomIn = zoomIn;
window.zoomOut = zoomOut;
window.resetView = resetView;
window.toggleElevation = toggleElevation;
window.toggleResources = toggleResources;
window.toggleBoundaries = toggleBoundaries;
window.figuresView = figuresView;
EOF