/**
 * World Factory - Dashboard Component
 * Displays world state summary and statistics
 */

class Dashboard {
    constructor(containerId) {
        this.container = document.getElementById(containerId);
        this.world = null;
        this.history = null;
        this.resources = null;
        this.disasters = null;
    }
    
    async loadWorld(worldId) {
        this.currentWorldId = worldId;
        
        try {
            // Load world metadata
            const worldResponse = await fetch(`${API_BASE}/worlds/${worldId}`);
            if (!worldResponse.ok) throw new Error('Failed to load world');
            this.world = await worldResponse.json();
            
            // Load history summary
            const historyResponse = await fetch(`${API_BASE}/worlds/${worldId}/history`);
            if (!historyResponse.ok) throw new Error('Failed to load history');
            this.history = await historyResponse.json();
            
            // Load planet data for detailed stats
            const planetResponse = await fetch(`${API_BASE}/worlds/${worldId}/planet`);
            if (!planetResponse.ok) throw new Error('Failed to load planet');
            const planet = await planetResponse.json();
            
            // Load resource summary
            const resourceResponse = await fetch(`${API_BASE}/worlds/${worldId}/resources/summary`);
            if (resourceResponse.ok) {
                this.resources = await resourceResponse.json();
            }
            
            // Load active disasters
            const disasterResponse = await fetch(`${API_BASE}/worlds/${worldId}/disasters`);
            if (disasterResponse.ok) {
                this.disasters = await disasterResponse.json();
            }
            
            // Calculate biome distribution
            const biomeStats = this.calculateBiomeStats(planet);
            
            this.render(biomeStats);
        } catch (err) {
            console.error('Error loading dashboard:', err);
            this.showError('Failed to load world data');
        }
    }
    
    calculateBiomeStats(planet) {
        const biomeCounts = {};
        const totalPolygons = planet.geography?.mesh?.polygons?.length || 0;
        
        if (planet.geography?.biomes) {
            for (const [polyId, biome] of Object.entries(planet.geography.biomes)) {
                const biomeName = biome.biome_type || 'unknown';
                biomeCounts[biomeName] = (biomeCounts[biomeName] || 0) + 1;
            }
        }
        
        // Calculate percentages
        const distribution = Object.entries(biomeCounts)
            .map(([name, count]) => ({
                name: this.formatBiomeName(name),
                count,
                percentage: totalPolygons > 0 ? (count / totalPolygons * 100).toFixed(1) : 0
            }))
            .sort((a, b) => b.count - a.count);
        
        return { distribution, totalPolygons };
    }
    
    formatBiomeName(name) {
        // Convert snake_case to Title Case
        return name
            .split('_')
            .map(word => word.charAt(0).toUpperCase() + word.slice(1))
            .join(' ');
    }
    
    render(biomeStats) {
        if (!this.container) return;
        
        const world = this.world;
        const history = this.history;
        
        this.container.innerHTML = `
            <!-- Overview Stats -->
            <div class="dashboard-section">
                <h3>Overview</h3>
                <div class="dashboard-grid">
                    <div class="stat-card">
                        <div class="value">${world.current_year}</div>
                        <div class="label">Current Year</div>
                    </div>
                    <div class="stat-card">
                        <div class="value">${world.config?.dimensions?.width || '?'}x${world.config?.dimensions?.height || '?'}</div>
                        <div class="label">Map Size</div>
                    </div>
                    <div class="stat-card">
                        <div class="value">${biomeStats.totalPolygons}</div>
                        <div class="label">Regions</div>
                    </div>
                    <div class="stat-card">
                        <div class="value">${world.seed || 'Random'}</div>
                        <div class="label">Seed</div>
                    </div>
                </div>
            </div>
            
            <!-- History Stats -->
            <div class="dashboard-section">
                <h3>Historical Statistics</h3>
                <div class="dashboard-grid">
                    <div class="stat-card">
                        <div class="value">${history?.events_count || 0}</div>
                        <div class="label">Total Events</div>
                    </div>
                    <div class="stat-card">
                        <div class="value">${history?.figures_count || 0}</div>
                        <div class="label">Notable Figures</div>
                    </div>
                    <div class="stat-card">
                        <div class="value">${history?.settlements_count || 0}</div>
                        <div class="label">Settlements</div>
                    </div>
                    <div class="stat-card">
                        <div class="value">${history?.artifacts_count || 0}</div>
                        <div class="label">Artifacts</div>
                    </div>
                </div>
            </div>
            
            <!-- Configuration -->
            <div class="dashboard-section">
                <h3>Generation Settings</h3>
                <div class="settings-grid">
                    <div class="setting-item">
                        <span class="setting-label">Pre-History Years</span>
                        <span class="setting-value">${world.config?.time?.pre_history_years || 0}</span>
                    </div>
                    <div class="setting-item">
                        <span class="setting-label">Sea Level</span>
                        <span class="setting-value">${((world.config?.geography?.sea_level || 0.3) * 100).toFixed(0)}%</span>
                    </div>
                    <div class="setting-item">
                        <span class="setting-label">Erosion Iterations</span>
                        <span class="setting-value">${world.config?.geography?.erosion_iterations || 0}</span>
                    </div>
                    <div class="setting-item">
                        <span class="setting-label">Lloyd Relaxation</span>
                        <span class="setting-value">${world.config?.geography?.lloyd_relaxation_iterations || 0} iterations</span>
                    </div>
                    <div class="setting-item">
                        <span class="setting-label">Resource Richness</span>
                        <span class="setting-value">${world.config?.resource_richness || 'normal'}</span>
                    </div>
                    <div class="setting-item">
                        <span class="setting-label">Disaster Frequency</span>
                        <span class="setting-value">${world.config?.disaster_frequency || 'medium'}</span>
                    </div>
                </div>
            </div>
            
            <!-- Biome Distribution -->
            <div class="dashboard-section">
                <h3>Biome Distribution</h3>
                <div class="biome-chart">
                    ${this.renderBiomeBars(biomeStats.distribution)}
                </div>
            </div>
            
            <!-- Resource Summary -->
            ${this.resources ? this.renderResourceSummary() : ''}
            
            <!-- Active Disasters -->
            ${this.disasters ? this.renderActiveDisasters() : ''}
            
            <!-- Quick Actions -->
            <div class="dashboard-section">
                <h3>Actions</h3>
                <div style="display: flex; gap: 1rem; flex-wrap: wrap;">
                    <button class="btn btn-secondary" onclick="dashboard.exportJson()">
                        Export JSON
                    </button>
                    <button class="btn btn-secondary" onclick="dashboard.exportWfw()">
                        Download .wfw
                    </button>
                    <button class="btn btn-secondary" onclick="dashboard.deleteWorld()" style="background: #4a1a1a;">
                        Delete World
                    </button>
                </div>
            </div>
        `;
        
        // Store current world ID for actions
        this.currentWorldId = this.world.id;
    }
    
    renderBiomeBars(distribution) {
        if (!distribution || distribution.length === 0) {
            return '<p class="loading">No biome data available.</p>';
        }
        
        // Only show top biomes
        const topBiomes = distribution.slice(0, 10);
        const maxPercentage = Math.max(...topBiomes.map(b => parseFloat(b.percentage)));
        
        return topBiomes.map(biome => {
            const barWidth = maxPercentage > 0 ? (biome.percentage / maxPercentage * 100) : 0;
            const color = this.getBiomeColor(biome.name);
            
            return `
                <div class="biome-bar-item">
                    <div class="biome-bar-label">
                        <span>${biome.name}</span>
                        <span>${biome.percentage}%</span>
                    </div>
                    <div class="biome-bar-track">
                        <div class="biome-bar-fill" style="width: ${barWidth}%; background: ${color};"></div>
                    </div>
                </div>
            `;
        }).join('');
    }
    
    getBiomeColor(name) {
        const colors = {
            'Ocean': '#0066be',
            'Tropical Rainforest': '#006400',
            'Tropical Savanna': '#9acd32',
            'Desert': '#edd4b8',
            'Temperate Forest': '#228b22',
            'Temperate Rainforest': '#005000',
            'Taiga': '#005050',
            'Tundra': '#8b8989',
            'Mountain': '#8b8989',
            'Alpine': '#776959',
            'Grassland': '#7cfc00',
            'Hills': '#8b7765',
            'Swamp': '#2f4f4f',
            'Lake': '#4169e1',
            'Freshwater': '#1e90ff',
            'Arctic': '#ffffff',
            'Snow': '#fffafa',
        };
        return colors[name] || '#808080';
    }
    
    async exportJson() {
        if (!this.currentWorldId) return;
        
        try {
            const response = await fetch(`${API_BASE}/worlds/${this.currentWorldId}/export/json`);
            if (!response.ok) throw new Error('Export failed');
            
            const blob = await response.blob();
            const url = URL.createObjectURL(blob);
            const a = document.createElement('a');
            a.href = url;
            a.download = `world-${this.currentWorldId}.json`;
            a.click();
            URL.revokeObjectURL(url);
        } catch (err) {
            alert('Export failed: ' + err.message);
        }
    }
    
    async exportWfw() {
        if (!this.currentWorldId) return;
        
        try {
            const response = await fetch(`${API_BASE}/worlds/${this.currentWorldId}/export`);
            if (!response.ok) throw new Error('Download failed');
            
            const blob = await response.blob();
            const url = URL.createObjectURL(blob);
            const a = document.createElement('a');
            a.href = url;
            a.download = `${this.currentWorldId}.wfw`;
            a.click();
            URL.revokeObjectURL(url);
        } catch (err) {
            alert('Download failed: ' + err.message);
        }
    }
    
    async deleteWorld() {
        if (!this.currentWorldId) return;
        
        const confirmed = confirm('Are you sure you want to delete this world? This action cannot be undone.');
        if (!confirmed) return;
        
        try {
            const response = await fetch(`${API_BASE}/worlds/${this.currentWorldId}`, {
                method: 'DELETE'
            });
            
            if (!response.ok) throw new Error('Delete failed');
            
            alert('World deleted successfully');
            hideWorldView();
            loadWorlds();
        } catch (err) {
            alert('Delete failed: ' + err.message);
        }
    }
    
    renderResourceSummary() {
        const r = this.resources;
        const dist = r.distribution || [];
        
        return `
            <div class="dashboard-section">
                <h3>📦 Resource Summary</h3>
                <div class="dashboard-grid">
                    <div class="stat-card">
                        <div class="value">${r.total_locations}</div>
                        <div class="label">Resource Locations</div>
                    </div>
                    <div class="stat-card">
                        <div class="value">${r.total_resources}</div>
                        <div class="label">Total Resources</div>
                    </div>
                    <div class="stat-card">
                        <div class="value">${(r.average_abundance * 100).toFixed(1)}%</div>
                        <div class="label">Avg. Abundance</div>
                    </div>
                </div>
                
                <div class="resource-chart">
                    <h4>Distribution by Category</h4>
                    ${this.renderResourceBars(dist)}
                </div>
                
                ${r.resource_counts ? `
                    <div class="resource-details">
                        <h4>Resource Types</h4>
                        <div class="resource-tags">
                            ${Object.entries(r.resource_counts).map(([type, count]) => `
                                <span class="resource-tag">${type}: ${count}</span>
                            `).join('')}
                        </div>
                    </div>
                ` : ''}
            </div>
        `;
    }
    
    renderResourceBars(distribution) {
        if (!distribution || distribution.length === 0) {
            return '<p class="loading">No resource data available.</p>';
        }
        
        const colors = {
            'Minerals': '#ffd700',
            'Energy': '#ff6b6b',
            'Materials': '#8b4513',
            'Organic': '#90ee90',
            'Water': '#00bfff',
            'Other': '#808080',
        };
        
        return distribution.map(item => {
            const color = colors[item.category] || '#808080';
            return `
                <div class="resource-bar-item">
                    <div class="resource-bar-label">
                        <span>${item.category}</span>
                        <span>${item.count} (${item.percentage.toFixed(1)}%)</span>
                    </div>
                    <div class="resource-bar-track">
                        <div class="resource-bar-fill" style="width: ${item.percentage}%; background: ${color};"></div>
                    </div>
                </div>
            `;
        }).join('');
    }
    
    renderActiveDisasters() {
        const d = this.disasters;
        const recent = d.recent_disasters || [];
        
        if (recent.length === 0) {
            return `
                <div class="dashboard-section">
                    <h3>⚠️ Disasters</h3>
                    <p style="color: var(--text-secondary);">No natural disasters recorded.</p>
                </div>
            `;
        }
        
        const severityColors = {
            'high': '#f44336',
            'medium': '#ff9800',
            'low': '#4caf50',
        };
        
        return `
            <div class="dashboard-section disasters-section">
                <h3>⚠️ Natural Disasters</h3>
                <div class="disasters-list">
                    ${recent.slice(0, 10).map(disaster => `
                        <div class="disaster-item disaster-${disaster.severity}">
                            <div class="disaster-header">
                                <span class="disaster-year">Year ${disaster.year}</span>
                                <span class="severity-badge" style="background: ${severityColors[disaster.severity] || '#808080'};">
                                    ${disaster.severity}
                                </span>
                            </div>
                            <div class="disaster-description">${this.escapeHtml(disaster.description)}</div>
                            ${disaster.affected_settlements > 0 ? `
                                <div class="disaster-impact">
                                    Affected settlements: ${disaster.affected_settlements}
                                </div>
                            ` : ''}
                        </div>
                    `).join('')}
                </div>
            </div>
        `;
    }
    
    escapeHtml(text) {
        const div = document.createElement('div');
        div.textContent = text;
        return div.innerHTML;
    }
    
    showError(message) {
        if (this.container) {
            this.container.innerHTML = `<div class="error">${message}</div>`;
        }
    }
}

// Export for use in main app
window.Dashboard = Dashboard;
