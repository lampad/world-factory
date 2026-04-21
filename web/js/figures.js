/**
 * World Factory - Figures Component
 * Displays historical figures with detailed profiles
 */

class FiguresView {
    constructor(containerId) {
        this.container = document.getElementById(containerId);
        this.worldId = null;
        this.figures = [];
        this.selectedFigure = null;
        this.filter = 'all';
    }
    
    async loadFigures(worldId) {
        this.worldId = worldId;
        
        try {
            const response = await fetch(`${API_BASE}/worlds/${worldId}/figures`);
            if (!response.ok) throw new Error('Failed to load figures');
            
            const data = await response.json();
            this.figures = data.figures || [];
            
            this.render();
        } catch (err) {
            console.error('Error loading figures:', err);
            this.showError('Failed to load historical figures');
        }
    }
    
    render() {
        if (!this.container) return;
        
        this.container.innerHTML = `
            <div class="figures-layout">
                <!-- Figures List -->
                <div class="figures-list">
                    <div class="figures-controls">
                        <input type="text" id="figure-search" placeholder="Search figures..." 
                               style="flex: 1; padding: 0.5rem; border-radius: 4px; border: 1px solid var(--bg-tertiary); background: var(--bg-primary); color: var(--text-primary);">
                        <select id="figure-filter" style="padding: 0.5rem; border-radius: 4px; border: 1px solid var(--bg-tertiary); background: var(--bg-primary); color: var(--text-primary);">
                            <option value="all">All Figures</option>
                            <option value="notable">Notable Only</option>
                        </select>
                    </div>
                    
                    <div class="figures-count">
                        ${this.figures.length} figures
                    </div>
                    
                    <div class="figures-grid">
                        ${this.figures.map(f => this.renderFigureCard(f)).join('')}
                    </div>
                    
                    ${this.figures.length === 0 ? '<p class="loading">No historical figures recorded.</p>' : ''}
                </div>
                
                <!-- Figure Detail Panel -->
                <div class="figure-detail-panel" id="figure-detail-panel">
                    ${this.selectedFigure ? this.renderFigureDetail(this.selectedFigure) : `
                        <div class="no-selection">
                            <p>Select a figure to view details</p>
                        </div>
                    `}
                </div>
            </div>
        `;
        
        this.setupListeners();
    }
    
    renderFigureCard(figure) {
        const birth = this.formatYear(figure.birth_year);
        const death = figure.death_year > 0 ? this.formatYear(figure.death_year) : 'Present';
        const lifespan = figure.death_year > 0 ? figure.death_year - figure.birth_year : '?';
        
        return `
            <div class="figure-card" onclick="figuresView.selectFigure('${figure.id}')">
                <h4>${this.escapeHtml(figure.name)}</h4>
                <div class="figure-meta">
                    <span>${figure.species}</span>
                    <span>${birth} - ${death}</span>
                </div>
                ${figure.titles && figure.titles.length > 0 ? `
                    <div class="figure-titles">
                        ${figure.titles.slice(0, 2).map(t => `<span class="impact-badge">${t}</span>`).join('')}
                    </div>
                ` : ''}
                <div class="impact-badge" style="background: ${this.getImpactColor(figure.impact_score)};">
                    Impact: ${figure.impact_score}
                </div>
            </div>
        `;
    }
    
    renderFigureDetail(figure) {
        const birth = this.formatYear(figure.birth_year);
        const death = figure.death_year > 0 ? this.formatYear(figure.death_year) : 'Present';
        const lifespan = figure.death_year > 0 ? figure.death_year - figure.birth_year : 'Unknown';
        
        return `
            <div class="figure-detail">
                <div class="figure-header">
                    <h2>${this.escapeHtml(figure.name)}</h2>
                    ${figure.titles && figure.titles.length > 0 ? `
                        <div class="figure-titles-full">
                            ${figure.titles.map(t => `<span class="title-badge">${t}</span>`).join('')}
                        </div>
                    ` : ''}
                </div>
                
                <div class="figure-info-grid">
                    <div class="info-item">
                        <span class="info-label">Species</span>
                        <span class="info-value">${figure.species}</span>
                    </div>
                    <div class="info-item">
                        <span class="info-label">Lifespan</span>
                        <span class="info-value">${birth} - ${death} (${lifespan} years)</span>
                    </div>
                    <div class="info-item">
                        <span class="info-label">Impact Score</span>
                        <span class="info-value impact-score" style="color: ${this.getImpactColor(figure.impact_score)};">
                            ${figure.impact_score}/100
                        </span>
                    </div>
                </div>
                
                ${figure.traits && figure.traits.length > 0 ? `
                    <div class="figure-section">
                        <h4>Personality Traits</h4>
                        <div class="traits-list">
                            ${figure.traits.map(t => `<span class="trait-badge">${t}</span>`).join('')}
                        </div>
                    </div>
                ` : ''}
                
                ${figure.deeds && figure.deeds.length > 0 ? `
                    <div class="figure-section">
                        <h4>Deeds & Accomplishments</h4>
                        <div class="deeds-timeline">
                            ${figure.deeds.map(deed => this.renderDeed(deed)).join('')}
                        </div>
                    </div>
                ` : ''}
                
                ${figure.biography ? `
                    <div class="figure-section">
                        <h4>Biography</h4>
                        <p class="biography-text">${this.escapeHtml(figure.biography)}</p>
                    </div>
                ` : ''}
                
                <div class="figure-actions">
                    <button class="btn btn-secondary" onclick="figuresView.showRelatedEvents('${figure.id}')">
                        View Related Events
                    </button>
                    ${figure.society_id ? `
                        <button class="btn btn-secondary" onclick="figuresView.showRelatedSettlements('${figure.society_id}')">
                            View Society
                        </button>
                    ` : ''}
                </div>
            </div>
            
            <!-- Related Events Section (loaded dynamically) -->
            <div id="figure-related-events" class="figure-section" style="display: none;">
                <h4>Related Events</h4>
                <div id="related-events-content">
                    <p class="loading">Loading events...</p>
                </div>
            </div>
        `;
    }
    
    renderDeed(deed) {
        const year = this.formatYear(deed.year);
        const icon = this.getDeedIcon(deed.deed_type);
        
        return `
            <div class="deed-item">
                <div class="deed-icon">${icon}</div>
                <div class="deed-info">
                    <div class="deed-year">${year}</div>
                    <div class="deed-type">${this.formatDeedType(deed.deed_type)}</div>
                    <div class="deed-name">${this.escapeHtml(deed.name)}</div>
                </div>
            </div>
        `;
    }
    
    getDeedIcon(deedType) {
        const icons = {
            founded_city: '🏛️',
            destroyed_city: '🔥',
            won_battle: '⚔️',
            lost_battle: '💀',
            discovered_resource: '💎',
            discovered_artifact: '📜',
            created_artifact: '✨',
            activated_artifact: '⚡',
            united_people: '🤝',
            split_people: '⚡',
            built_wonder: '🏗️',
            led_migration: '🚶',
            signed_treaty: '📜',
            broke_treaty: '📋',
        };
        return icons[deedType] || '⭐';
    }
    
    formatDeedType(deedType) {
        return deedType
            .split('_')
            .map(word => word.charAt(0).toUpperCase() + word.slice(1))
            .join(' ');
    }
    
    getImpactColor(score) {
        if (score >= 80) return '#ffd700'; // Gold
        if (score >= 60) return '#4caf50'; // Green
        if (score >= 40) return '#2196f3'; // Blue
        if (score >= 20) return '#ff9800'; // Orange
        return '#9e9e9e'; // Gray
    }
    
    formatYear(year) {
        if (year < 0) return `${Math.abs(year)} BCE`;
        return `${year} CE`;
    }
    
    async selectFigure(figureId) {
        // Highlight selected card
        document.querySelectorAll('.figure-card').forEach(card => {
            card.classList.remove('selected');
        });
        
        try {
            const response = await fetch(`${API_BASE}/worlds/${this.worldId}/figures/${figureId}`);
            if (!response.ok) throw new Error('Failed to load figure details');
            
            const detail = await response.json();
            this.selectedFigure = detail.figure;
            
            // Update detail panel
            const panel = document.getElementById('figure-detail-panel');
            if (panel) {
                panel.innerHTML = this.renderFigureDetail(this.selectedFigure);
                this.setupDetailListeners();
            }
        } catch (err) {
            console.error('Error selecting figure:', err);
            // Fallback to local figure data
            const figure = this.figures.find(f => f.id === figureId);
            if (figure) {
                this.selectedFigure = figure;
                const panel = document.getElementById('figure-detail-panel');
                if (panel) {
                    panel.innerHTML = this.renderFigureDetail(this.selectedFigure);
                    this.setupDetailListeners();
                }
            }
        }
    }
    
    async showRelatedEvents(figureId) {
        const section = document.getElementById('figure-related-events');
        const content = document.getElementById('related-events-content');
        
        if (!section || !content) return;
        
        section.style.display = 'block';
        
        try {
            const response = await fetch(`${API_BASE}/worlds/${this.worldId}/figures/${figureId}`);
            if (!response.ok) throw new Error('Failed to load figure details');
            
            const detail = await response.json();
            
            if (detail.related_events && detail.related_events.length > 0) {
                content.innerHTML = detail.related_events.map(e => `
                    <div class="related-event-item">
                        <span class="event-year">${this.formatYear(e.year)}</span>
                        <span class="event-type-badge">${e.event_type}</span>
                        <span class="event-desc">${this.escapeHtml(e.description)}</span>
                    </div>
                `).join('');
            } else {
                content.innerHTML = '<p>No related events found.</p>';
            }
        } catch (err) {
            content.innerHTML = '<p class="error">Failed to load events.</p>';
        }
    }
    
    showRelatedSettlements(societyId) {
        // Could open a modal or navigate to settlements tab
        alert(`Showing settlements for society: ${societyId}`);
    }
    
    setupListeners() {
        const searchInput = document.getElementById('figure-search');
        if (searchInput) {
            let timeout;
            searchInput.addEventListener('input', (e) => {
                clearTimeout(timeout);
                timeout = setTimeout(() => {
                    this.filterFigures(e.target.value);
                }, 300);
            });
        }
        
        const filterSelect = document.getElementById('figure-filter');
        if (filterSelect) {
            filterSelect.addEventListener('change', (e) => {
                this.filter = e.target.value;
                this.render();
            });
        }
    }
    
    setupDetailListeners() {
        // Any additional listeners for detail panel
    }
    
    filterFigures(query) {
        const searchLower = query.toLowerCase();
        
        const filtered = this.figures.filter(f => 
            f.name.toLowerCase().includes(searchLower) ||
            (f.titles && f.titles.some(t => t.toLowerCase().includes(searchLower))) ||
            f.species.toLowerCase().includes(searchLower)
        );
        
        // Re-render with filtered list
        const grid = this.container.querySelector('.figures-grid');
        if (grid) {
            grid.innerHTML = filtered.map(f => this.renderFigureCard(f)).join('');
        }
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

// Global instance
window.FiguresView = FiguresView;