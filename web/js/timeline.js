/**
 * World Factory - Timeline Component
 * Displays historical events with filtering and search
 */

class Timeline {
    constructor(containerId) {
        this.container = document.getElementById(containerId);
        this.events = [];
        this.filteredEvents = [];
        this.filterType = 'all';
        this.filterSociety = 'all';
        this.searchQuery = '';
        this.currentPage = 1;
        this.pageSize = 50;
    }
    
    async loadEvents(worldId) {
        try {
            const response = await fetch(`${API_BASE}/worlds/${worldId}/history/events`);
            if (!response.ok) throw new Error('Failed to load events');
            
            const data = await response.json();
            this.events = data.events || [];
            this.applyFilters();
            this.render();
        } catch (err) {
            console.error('Error loading timeline:', err);
            this.showError('Failed to load timeline events');
        }
    }
    
    setFilter(type, society = 'all') {
        this.filterType = type;
        this.filterSociety = society;
        this.currentPage = 1;
        this.applyFilters();
        this.render();
    }
    
    setSearch(query) {
        this.searchQuery = query.toLowerCase();
        this.currentPage = 1;
        this.applyFilters();
        this.render();
    }
    
    applyFilters() {
        this.filteredEvents = this.events.filter(event => {
            // Type filter
            if (this.filterType !== 'all') {
                const eventType = this.getEventType(event);
                if (eventType !== this.filterType) return false;
            }
            
            // Society filter
            if (this.filterSociety !== 'all') {
                if (!event.participants || !event.participants.includes(this.filterSociety)) {
                    return false;
                }
            }
            
            // Search filter
            if (this.searchQuery) {
                const searchable = [
                    event.description,
                    event.event_type,
                    event.year?.toString(),
                    ...(event.participants || [])
                ].join(' ').toLowerCase();
                
                if (!searchable.includes(this.searchQuery)) return false;
            }
            
            return true;
        });
    }
    
    getEventType(event) {
        if (!event.event_type) return 'other';
        
        const type = event.event_type.toLowerCase();
        
        if (type.includes('natural') || type.includes('climate') || type.includes('disaster')) {
            return 'natural';
        }
        if (type.includes('settlement') || type.includes('migrate') || type.includes('founding')) {
            return 'settlement';
        }
        if (type.includes('war') || type.includes('battle') || type.includes('conflict')) {
            return 'war';
        }
        if (type.includes('discover') || type.includes('technology') || type.includes('invention')) {
            return 'discovery';
        }
        if (type.includes('cultural') || type.includes('religion') || type.includes('art')) {
            return 'cultural';
        }
        if (type.includes('catastrophe') || type.includes('extinction') || type.includes('collapse')) {
            return 'catastrophe';
        }
        
        return 'other';
    }
    
    render() {
        if (!this.container) return;
        
        // Render controls
        const controlsHtml = this.renderControls();
        
        // Calculate pagination
        const totalPages = Math.ceil(this.filteredEvents.length / this.pageSize);
        const startIdx = (this.currentPage - 1) * this.pageSize;
        const endIdx = Math.min(startIdx + this.pageSize, this.filteredEvents.length);
        const pageEvents = this.filteredEvents.slice(startIdx, endIdx);
        
        // Render events
        const eventsHtml = pageEvents.length > 0
            ? this.renderEvents(pageEvents)
            : '<p class="loading">No events match your filters.</p>';
        
        // Render pagination
        const paginationHtml = this.renderPagination(totalPages);
        
        this.container.innerHTML = controlsHtml + eventsHtml + paginationHtml;
        
        // Set up event listeners
        this.setupListeners();
    }
    
    renderControls() {
        // Get unique event types
        const types = [...new Set(this.events.map(e => this.getEventType(e)))];
        
        // Get unique societies
        const societies = new Set();
        this.events.forEach(e => {
            if (e.participants) {
                e.participants.forEach(p => societies.add(p));
            }
        });
        
        return `
            <div class="timeline-controls">
                <div class="filter-group">
                    <label>Type:</label>
                    <select id="timeline-type-filter">
                        <option value="all" ${this.filterType === 'all' ? 'selected' : ''}>All Events</option>
                        ${types.map(type => `
                            <option value="${type}" ${this.filterType === type ? 'selected' : ''}>
                                ${this.formatTypeName(type)}
                            </option>
                        `).join('')}
                    </select>
                </div>
                
                <div class="filter-group">
                    <label>Search:</label>
                    <input type="text" id="timeline-search" placeholder="Search events..." 
                           value="${this.searchQuery}" style="width: 200px;">
                </div>
                
                <div class="filter-group" style="margin-left: auto;">
                    <span class="event-count">${this.filteredEvents.length} events</span>
                </div>
            </div>
        `;
    }
    
    renderEvents(events) {
        return `
            <div class="timeline">
                ${events.map(event => this.renderEvent(event)).join('')}
            </div>
        `;
    }
    
    renderEvent(event) {
        const type = this.getEventType(event);
        // Use nullish coalescing (??) instead of || to handle year 0 correctly
        const year = event.year ?? '?';
        const description = event.description || 'No description available.';
        
        // Format participants as readable strings (each is an object with participant_type, id, role)
        let participantsStr = '';
        if (event.participants && event.participants.length > 0) {
            const participantLabels = event.participants.map(p => {
                if (typeof p === 'object') {
                    // Extract readable info from participant object
                    const type = p.participant_type || p.type || 'unknown';
                    const role = p.role || '';
                    return role ? `${type} (${role})` : type;
                }
                return String(p);
            });
            participantsStr = participantLabels.join(', ');
        }
        
        return `
            <div class="timeline-event event-type-${type}">
                <div>
                    <span class="year">Year ${year}</span>
                    <span class="type">${event.event_type || 'Event'}</span>
                </div>
                <div class="description">${this.escapeHtml(description)}</div>
                ${participantsStr ? `<div class="participants">Participants: ${this.escapeHtml(participantsStr)}</div>` : ''}
            </div>
        `;
    }
    
    renderPagination(totalPages) {
        if (totalPages <= 1) return '';
        
        let pages = [];
        for (let i = 1; i <= totalPages; i++) {
            if (
                i === 1 || 
                i === totalPages || 
                (i >= this.currentPage - 2 && i <= this.currentPage + 2)
            ) {
                pages.push(i);
            } else if (pages[pages.length - 1] !== '...') {
                pages.push('...');
            }
        }
        
        return `
            <div class="pagination" style="display: flex; justify-content: center; gap: 0.5rem; margin-top: 1rem;">
                <button class="btn btn-secondary" ${this.currentPage === 1 ? 'disabled' : ''} 
                        onclick="timeline.goToPage(${this.currentPage - 1})">Previous</button>
                ${pages.map(page => page === '...' 
                    ? '<span style="padding: 0.5rem;">...</span>'
                    : `<button class="btn ${page === this.currentPage ? 'btn-primary' : 'btn-secondary'}" 
                              onclick="timeline.goToPage(${page})">${page}</button>`
                ).join('')}
                <button class="btn btn-secondary" ${this.currentPage === totalPages ? 'disabled' : ''} 
                        onclick="timeline.goToPage(${this.currentPage + 1})">Next</button>
            </div>
        `;
    }
    
    setupListeners() {
        const typeFilter = document.getElementById('timeline-type-filter');
        if (typeFilter) {
            typeFilter.addEventListener('change', (e) => {
                this.setFilter(e.target.value, this.filterSociety);
            });
        }
        
        const searchInput = document.getElementById('timeline-search');
        if (searchInput) {
            let timeout;
            searchInput.addEventListener('input', (e) => {
                clearTimeout(timeout);
                timeout = setTimeout(() => {
                    this.setSearch(e.target.value);
                }, 300);
            });
        }
    }
    
    goToPage(page) {
        const totalPages = Math.ceil(this.filteredEvents.length / this.pageSize);
        this.currentPage = Math.max(1, Math.min(page, totalPages));
        this.render();
        
        // Scroll to top of timeline
        this.container.scrollIntoView({ behavior: 'smooth' });
    }
    
    formatTypeName(type) {
        const names = {
            natural: 'Natural Events',
            settlement: 'Settlement',
            war: 'Wars & Conflicts',
            discovery: 'Discoveries',
            cultural: 'Cultural',
            catastrophe: 'Catastrophes',
            other: 'Other'
        };
        return names[type] || type;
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
window.Timeline = Timeline;
