/**
 * World Factory - Map View Module
 * Handles canvas rendering, pan/zoom controls, and polygon interactions
 */

// Biome color palette (must match src/world/entities/biome.rs BiomeType enum order)
// Order: Tropical(0-2), Desert(3-4), Temperate(5-9), Boreal(10-11), Polar(12-13), Freshwater(14-16), Hills/Savanna(17-18), Marine(19-22), Mountain(23-24)
const BIOME_COLORS = {
    0: { r: 0, g: 100, b: 0 },       // TropicalRainforest
    1: { r: 154, g: 205, b: 50 },   // TropicalSavanna
    2: { r: 34, g: 139, b: 34 },    // TropicalSeasonalForest
    3: { r: 237, g: 201, b: 175 },  // Desert
    4: { r: 189, g: 183, b: 107 },  // Scrubland
    5: { r: 0, g: 80, b: 0 },       // TemperateRainforest
    6: { r: 34, g: 139, b: 34 },    // TemperateForest
    7: { r: 85, g: 107, b: 47 },    // TemperateSeasonalForest
    8: { r: 124, g: 252, b: 0 },    // Grassland
    9: { r: 107, g: 142, b: 35 },  // Woodland
    10: { r: 0, g: 80, b: 80 },     // Taiga
    11: { r: 255, g: 250, b: 250 }, // Snow
    12: { r: 139, g: 137, b: 137 }, // Tundra
    13: { r: 255, g: 255, b: 255 }, // Arctic
    14: { r: 30, g: 144, b: 255 }, // Freshwater
    15: { r: 65, g: 105, b: 225 },  // Lake
    16: { r: 47, g: 79, b: 79 },    // Swamp
    17: { r: 139, g: 119, b: 101 }, // Hills
    18: { r: 188, g: 170, b: 100 }, // Savanna
    19: { r: 0, g: 119, b: 190 },   // Ocean
    20: { r: 139, g: 69, b: 19 },   // Volcanic
    21: { r: 106, g: 90, b: 205 },  // Coastal
    22: { r: 255, g: 127, b: 80 },  // Reef
    23: { r: 119, g: 107, b: 89 },  // Alpine
    24: { r: 139, g: 137, b: 137 }, // Mountain
};

// Biome names for tooltips (must match src/world/entities/biome.rs BiomeType enum order)
const BIOME_NAMES = {
    0: 'Tropical Rainforest',
    1: 'Tropical Savanna',
    2: 'Tropical Seasonal Forest',
    3: 'Desert',
    4: 'Scrubland',
    5: 'Temperate Rainforest',
    6: 'Temperate Forest',
    7: 'Temperate Seasonal Forest',
    8: 'Grassland',
    9: 'Woodland',
    10: 'Taiga',
    11: 'Snow',
    12: 'Tundra',
    13: 'Arctic',
    14: 'Freshwater',
    15: 'Lake',
    16: 'Swamp',
    17: 'Hills',
    18: 'Savanna',
    19: 'Ocean',
    20: 'Volcanic',
    21: 'Coastal',
    22: 'Reef',
    23: 'Alpine',
    24: 'Mountain',
};

// Resource colors
const RESOURCE_COLORS = {
    mineral: '#ffd700',
    energy: '#ff6b6b',
    material: '#8b4513',
    organic: '#90ee90',
    agricultural: '#daa520',
    water: '#00bfff',
};

class MapView {
    constructor(canvasId, options = {}) {
        this.canvas = document.getElementById(canvasId);
        this.ctx = this.canvas.getContext('2d');
        
        // View state
        this.zoom = 1.0;
        this.minZoom = 0.5;
        this.maxZoom = 4.0;
        this.panX = 0;
        this.panY = 0;
        
        // Drag state
        this.isDragging = false;
        this.lastMouseX = 0;
        this.lastMouseY = 0;
        
        // Map data
        this.mapData = null;
        this.worldId = null;
        
        // Display options
        this.showElevation = false;
        this.showResources = false;
        this.showBiomeLabels = false;
        this.showBoundaries = false;
        
        // Political boundaries data
        this.settlementsData = null;
        this.societyColors = {};
        
        // Tooltip
        this.tooltip = null;
        
        // Scale for world coordinates
        this.scaleX = 1;
        this.scaleY = 1;
        this.offsetX = 0;
        this.offsetY = 0;
        
        this.init();
    }
    
    init() {
        // Set up canvas size
        this.resize();
        
        // Event listeners
        this.setupMouseEvents();
        this.setupWheelZoom();
        
        // Handle resize
        window.addEventListener('resize', () => this.resize());
    }
    
    resize() {
        const container = this.canvas.parentElement;
        const rect = container.getBoundingClientRect();
        
        // Use container dimensions, or fall back to canvas CSS dimensions
        let width = rect.width;
        let height = rect.height;
        
        // If container has 0 dimensions, use canvas's CSS computed height
        if (width === 0 || height === 0) {
            // Try to get dimensions from canvas style
            const style = window.getComputedStyle(this.canvas);
            const cssHeight = parseFloat(style.height) || 500;
            const cssWidth = parseFloat(style.width) || 800;
            
            // Get parent width from computed style
            const parentStyle = window.getComputedStyle(container);
            const parentWidth = parseFloat(parentStyle.width) || cssWidth;
            
            width = width || parentWidth;
            height = height || cssHeight;
        }
        
        // Use device pixel ratio for sharp rendering
        const dpr = window.devicePixelRatio || 1;
        this.canvas.width = width * dpr;
        this.canvas.height = height * dpr;
        this.canvas.style.width = width + 'px';
        this.canvas.style.height = height + 'px';
        
        // Reset transform before applying new scale (ctx.scale() is cumulative!)
        this.ctx.setTransform(1, 0, 0, 1, 0, 0);
        this.ctx.scale(dpr, dpr);
        
        // Update dimensions
        this.displayWidth = width;
        this.displayHeight = height;
        
        // Re-render if we have data
        if (this.mapData) {
            this.calculateTransform();
            this.render();
        }
    }
    
    calculateTransform() {
        if (!this.mapData) return;
        
        // Calculate scale to fit world in canvas
        const worldWidth = this.mapData.width;
        const worldHeight = this.mapData.height;
        
        this.scaleX = this.displayWidth / worldWidth;
        this.scaleY = this.displayHeight / worldHeight;
        this.scale = Math.min(this.scaleX, this.scaleY) * this.zoom;
        
        // Center the world
        this.offsetX = (this.displayWidth - worldWidth * this.scale) / 2 + this.panX;
        this.offsetY = (this.displayHeight - worldHeight * this.scale) / 2 + this.panY;
    }
    
    setupMouseEvents() {
        // Mouse down - start dragging
        this.canvas.addEventListener('mousedown', (e) => {
            this.isDragging = true;
            this.lastMouseX = e.clientX;
            this.lastMouseY = e.clientY;
            this.canvas.style.cursor = 'grabbing';
        });
        
        // Mouse move - pan or select
        this.canvas.addEventListener('mousemove', (e) => {
            if (this.isDragging) {
                const dx = e.clientX - this.lastMouseX;
                const dy = e.clientY - this.lastMouseY;
                this.panX += dx;
                this.panY += dy;
                this.lastMouseX = e.clientX;
                this.lastMouseY = e.clientY;
                this.calculateTransform();
                this.render();
            } else {
                this.handleHover(e);
            }
        });
        
        // Mouse up - stop dragging
        this.canvas.addEventListener('mouseup', () => {
            this.isDragging = false;
            this.canvas.style.cursor = 'grab';
        });
        
        // Mouse leave - stop dragging and hide tooltip
        this.canvas.addEventListener('mouseleave', () => {
            this.isDragging = false;
            this.canvas.style.cursor = 'grab';
            this.hideTooltip();
        });
        
        // Click - show polygon info
        this.canvas.addEventListener('click', (e) => {
            if (!this.isDragging) {
                this.handleClick(e);
            }
        });
        
        // Touch events for mobile
        this.setupTouchEvents();
    }
    
    setupTouchEvents() {
        let lastTouchDist = 0;
        let lastTouchX = 0;
        let lastTouchY = 0;
        
        this.canvas.addEventListener('touchstart', (e) => {
            if (e.touches.length === 1) {
                this.isDragging = true;
                lastTouchX = e.touches[0].clientX;
                lastTouchY = e.touches[0].clientY;
            } else if (e.touches.length === 2) {
                lastTouchDist = this.getTouchDistance(e.touches);
            }
        });
        
        this.canvas.addEventListener('touchmove', (e) => {
            e.preventDefault();
            
            if (e.touches.length === 1 && this.isDragging) {
                const dx = e.touches[0].clientX - lastTouchX;
                const dy = e.touches[0].clientY - lastTouchY;
                this.panX += dx;
                this.panY += dy;
                lastTouchX = e.touches[0].clientX;
                lastTouchY = e.touches[0].clientY;
                this.calculateTransform();
                this.render();
            } else if (e.touches.length === 2) {
                const dist = this.getTouchDistance(e.touches);
                const scale = dist / lastTouchDist;
                this.zoom = Math.max(this.minZoom, Math.min(this.maxZoom, this.zoom * scale));
                lastTouchDist = dist;
                this.calculateTransform();
                this.render();
                this.updateZoomDisplay();
            }
        }, { passive: false });
        
        this.canvas.addEventListener('touchend', () => {
            this.isDragging = false;
        });
    }
    
    getTouchDistance(touches) {
        const dx = touches[0].clientX - touches[1].clientX;
        const dy = touches[0].clientY - touches[1].clientY;
        return Math.sqrt(dx * dx + dy * dy);
    }
    
    setupWheelZoom() {
        this.canvas.addEventListener('wheel', (e) => {
            e.preventDefault();
            
            const rect = this.canvas.getBoundingClientRect();
            const mouseX = e.clientX - rect.left;
            const mouseY = e.clientY - rect.top;
            
            const worldX = (mouseX - this.offsetX) / this.scale;
            const worldY = (mouseY - this.offsetY) / this.scale;
            
            const delta = e.deltaY > 0 ? 0.9 : 1.1;
            const newZoom = Math.max(this.minZoom, Math.min(this.maxZoom, this.zoom * delta));
            
            if (newZoom !== this.zoom) {
                this.zoom = newZoom;
                this.calculateTransform();
                
                this.offsetX = mouseX - worldX * this.scale;
                this.offsetY = mouseY - worldY * this.scale;
                
                this.panX = this.offsetX - (this.displayWidth - this.mapData.width * this.scale) / 2;
                this.panY = this.offsetY - (this.displayHeight - this.mapData.height * this.scale) / 2;
                
                this.calculateTransform();
                this.render();
                this.updateZoomDisplay();
            }
        }, { passive: false });
    }
    
    updateZoomDisplay() {
        const zoomEl = document.getElementById('zoom-level');
        if (zoomEl) {
            zoomEl.textContent = Math.round(this.zoom * 100) + '%';
        }
    }
    
    handleHover(e) {
        if (!this.mapData || this.isDragging) return;
        
        const rect = this.canvas.getBoundingClientRect();
        const mouseX = e.clientX - rect.left;
        const mouseY = e.clientY - rect.top;
        
        const polygon = this.findPolygonAtPoint(mouseX, mouseY);
        
        if (polygon) {
            this.showTooltip(polygon, e.clientX, e.clientY);
            this.canvas.style.cursor = 'pointer';
        } else {
            this.hideTooltip();
            this.canvas.style.cursor = 'grab';
        }
    }
    
    handleClick(e) {
        if (!this.mapData) return;
        
        const rect = this.canvas.getBoundingClientRect();
        const mouseX = e.clientX - rect.left;
        const mouseY = e.clientY - rect.top;
        
        const polygon = this.findPolygonAtPoint(mouseX, mouseY);
        
        if (polygon) {
            console.log('Clicked polygon:', polygon.id);
        }
    }
    
    findPolygonAtPoint(screenX, screenY) {
        if (!this.mapData) return null;
        
        const worldX = (screenX - this.offsetX) / this.scale;
        const worldY = (screenY - this.offsetY) / this.scale;
        
        for (const poly of this.mapData.polygons) {
            if (this.pointInPolygon(worldX, worldY, poly.vertices)) {
                return poly;
            }
        }
        return null;
    }
    
    pointInPolygon(x, y, vertices) {
        if (vertices.length < 3) return false;
        
        let inside = false;
        for (let i = 0, j = vertices.length - 1; i < vertices.length; j = i++) {
            const xi = vertices[i].x, yi = vertices[i].y;
            const xj = vertices[j].x, yj = vertices[j].y;
            
            if (((yi > y) !== (yj > y)) && (x < (xj - xi) * (y - yi) / (yj - yi) + xi)) {
                inside = !inside;
            }
        }
        return inside;
    }
    
    showTooltip(polygon, x, y) {
        let tooltip = document.getElementById('polygon-tooltip');
        if (!tooltip) {
            tooltip = document.createElement('div');
            tooltip.id = 'polygon-tooltip';
            tooltip.className = 'tooltip';
            document.body.appendChild(tooltip);
        }
        
        const biomeName = BIOME_NAMES[polygon.biome] || 'Unknown';
        const elevation = (polygon.elevation * 100).toFixed(1);
        const temp = polygon.temperature ? (polygon.temperature * 100).toFixed(1) : 'N/A';
        const precip = polygon.precipitation ? (polygon.precipitation * 100).toFixed(1) : 'N/A';
        
        tooltip.innerHTML = `
            <h4>Region #${polygon.id}</h4>
            <div class="stat">
                <span>Biome</span>
                <span>${biomeName}</span>
            </div>
            <div class="stat">
                <span>Elevation</span>
                <span>${elevation}%</span>
            </div>
            <div class="stat">
                <span>Temperature</span>
                <span>${temp}%</span>
            </div>
            <div class="stat">
                <span>Precipitation</span>
                <span>${precip}%</span>
            </div>
        `;
        
        const tooltipX = Math.min(x + 15, window.innerWidth - 320);
        const tooltipY = Math.min(y + 15, window.innerHeight - tooltip.offsetHeight - 20);
        tooltip.style.left = tooltipX + 'px';
        tooltip.style.top = tooltipY + 'px';
        tooltip.classList.add('visible');
    }
    
    hideTooltip() {
        const tooltip = document.getElementById('polygon-tooltip');
        if (tooltip) {
            tooltip.classList.remove('visible');
        }
    }
    
    loadMapData(mapData) {
        this.mapData = mapData;
        this.zoom = 1.0;
        this.panX = 0;
        this.panY = 0;
        // Ensure canvas has correct dimensions (might not be set if canvas was hidden during init)
        this.resize();
        this.calculateTransform();
        this.render();
        this.updateZoomDisplay();
    }
    
    render() {
        if (!this.mapData) return;
        
        const ctx = this.ctx;
        const width = this.displayWidth;
        const height = this.displayHeight;
        
        ctx.fillStyle = '#0a0a1a';
        ctx.fillRect(0, 0, width, height);
        
        this.drawGrid();
        
        for (const polygon of this.mapData.polygons) {
            this.drawPolygon(polygon);
        }
        
        if (this.showResources && this.mapData.resources) {
            this.drawResources();
        }
        
        if (this.showBoundaries && this.settlementsData) {
            this.drawBoundaries();
        }
        
        for (const polygon of this.mapData.polygons) {
            this.drawPolygonBorder(polygon);
        }
    }
    
    drawGrid() {
        const ctx = this.ctx;
        const gridSize = 50 * this.scale;
        
        ctx.strokeStyle = 'rgba(255, 255, 255, 0.03)';
        ctx.lineWidth = 1;
        
        for (let x = this.offsetX % gridSize; x < this.displayWidth; x += gridSize) {
            ctx.beginPath();
            ctx.moveTo(x, 0);
            ctx.lineTo(x, this.displayHeight);
            ctx.stroke();
        }
        
        for (let y = this.offsetY % gridSize; y < this.displayHeight; y += gridSize) {
            ctx.beginPath();
            ctx.moveTo(0, y);
            ctx.lineTo(this.displayWidth, y);
            ctx.stroke();
        }
    }
    
    drawPolygon(polygon) {
        if (!polygon.vertices || polygon.vertices.length < 3) return;
        
        const ctx = this.ctx;
        const vertices = polygon.vertices;
        
        ctx.beginPath();
        ctx.moveTo(vertices[0].x * this.scale + this.offsetX, vertices[0].y * this.scale + this.offsetY);
        
        for (let i = 1; i < vertices.length; i++) {
            ctx.lineTo(vertices[i].x * this.scale + this.offsetX, vertices[i].y * this.scale + this.offsetY);
        }
        ctx.closePath();
        
        if (this.showElevation) {
            const elev = polygon.elevation;
            let r, g, b;
            if (elev < 0.3) {
                const t = elev / 0.3;
                r = 0;
                g = Math.floor(100 + t * 55);
                b = Math.floor(190 - t * 100);
            } else if (elev < 0.5) {
                const t = (elev - 0.3) / 0.2;
                r = Math.floor(34 + t * 50);
                g = Math.floor(139 + t * 60);
                b = Math.floor(34);
            } else if (elev < 0.7) {
                const t = (elev - 0.5) / 0.2;
                r = Math.floor(84 + t * 55);
                g = Math.floor(199 - t * 60);
                b = Math.floor(94 - t * 60);
            } else {
                const t = (elev - 0.7) / 0.3;
                r = Math.floor(139 + t * 116);
                g = Math.floor(139 - t * 90);
                b = Math.floor(34 + t * 221);
            }
            ctx.fillStyle = `rgb(${r}, ${g}, ${b})`;
        } else {
            const color = BIOME_COLORS[polygon.biome] || { r: 128, g: 128, b: 128 };
            ctx.fillStyle = `rgb(${color.r}, ${color.g}, ${color.b})`;
        }
        
        ctx.fill();
    }
    
    drawPolygonBorder(polygon) {
        if (!polygon.vertices || polygon.vertices.length < 3) return;
        
        const ctx = this.ctx;
        const vertices = polygon.vertices;
        
        ctx.beginPath();
        ctx.moveTo(vertices[0].x * this.scale + this.offsetX, vertices[0].y * this.scale + this.offsetY);
        
        for (let i = 1; i < vertices.length; i++) {
            ctx.lineTo(vertices[i].x * this.scale + this.offsetX, vertices[i].y * this.scale + this.offsetY);
        }
        ctx.closePath();
        
        ctx.strokeStyle = 'rgba(0, 0, 0, 0.3)';
        ctx.lineWidth = 1 / this.zoom;
        ctx.stroke();
    }
    
    drawResources() {
        if (!this.mapData.resources) return;
        
        const ctx = this.ctx;
        
        for (const resource of this.mapData.resources) {
            const polygon = this.mapData.polygons.find(p => p.id === resource.polygon_id);
            if (!polygon || !polygon.centroid) continue;
            
            const x = polygon.centroid.x * this.scale + this.offsetX;
            const y = polygon.centroid.y * this.scale + this.offsetY;
            
            if (x < 0 || x > this.displayWidth || y < 0 || y > this.displayHeight) continue;
            
            const size = Math.max(4, 8 * this.zoom);
            const color = this.getResourceColor(resource);
            
            ctx.beginPath();
            ctx.arc(x, y, size, 0, Math.PI * 2);
            ctx.fillStyle = color;
            ctx.fill();
            ctx.strokeStyle = 'rgba(255, 255, 255, 0.5)';
            ctx.lineWidth = 1;
            ctx.stroke();
        }
    }
    
    getResourceColor(resource) {
        const type = resource.type || resource.resource_type || '';
        const mineralTypes = ['iron', 'copper', 'gold', 'silver', 'gems', 'stone', 'sulfur', 'salt'];
        const energyTypes = ['coal', 'oil', 'naturalgas'];
        const materialTypes = ['clay', 'timber', 'bamboo'];
        const organicTypes = ['fish', 'game'];
        const agriTypes = ['grain', 'fruit'];
        const waterTypes = ['freshwater', 'undergroundwater'];
        
        if (mineralTypes.some(t => type.includes(t))) return RESOURCE_COLORS.mineral;
        if (energyTypes.some(t => type.includes(t))) return RESOURCE_COLORS.energy;
        if (materialTypes.some(t => type.includes(t))) return RESOURCE_COLORS.material;
        if (organicTypes.some(t => type.includes(t))) return RESOURCE_COLORS.organic;
        if (agriTypes.some(t => type.includes(t))) return RESOURCE_COLORS.agricultural;
        if (waterTypes.some(t => type.includes(t))) return RESOURCE_COLORS.water;
        
        return '#ffffff';
    }
    
    zoomIn() {
        this.zoom = Math.min(this.maxZoom, this.zoom * 1.2);
        this.calculateTransform();
        this.render();
        this.updateZoomDisplay();
    }
    
    zoomOut() {
        this.zoom = Math.max(this.minZoom, this.zoom / 1.2);
        this.calculateTransform();
        this.render();
        this.updateZoomDisplay();
    }
    
    resetView() {
        this.zoom = 1.0;
        this.panX = 0;
        this.panY = 0;
        this.calculateTransform();
        this.render();
        this.updateZoomDisplay();
    }
    
    toggleElevation() {
        this.showElevation = !this.showElevation;
        this.render();
        return this.showElevation;
    }
    
    toggleBoundaries() {
        this.showBoundaries = !this.showBoundaries;
        this.render();
        return this.showBoundaries;
    }
    
    toggleResources() {
        this.showResources = !this.showResources;
        this.render();
        return this.showResources;
    }
    
    async loadSettlementsData(worldId) {
        try {
            const response = await fetch(`${API_BASE}/worlds/${worldId}/settlements/map`);
            if (!response.ok) throw new Error('Failed to load settlements');
            
            const data = await response.json();
            this.settlementsData = data;
            
            // Generate colors for each society
            this.societyColors = {};
            const societies = [...new Set(data.territories.map(t => t.society_id))];
            const hueStep = 360 / Math.max(societies.length, 1);
            
            societies.forEach((societyId, idx) => {
                const hue = (idx * hueStep + 30) % 360;
                this.societyColors[societyId] = `hsla(${hue}, 70%, 50%, 0.4)`;
            });
            
            this.render();
        } catch (err) {
            console.error('Error loading settlements:', err);
        }
    }
    
    drawBoundaries() {
        if (!this.settlementsData || !this.showBoundaries) return;
        
        const ctx = this.ctx;
        
        // Draw territory fills for each society
        for (const territory of this.settlementsData.territories) {
            const color = this.societyColors[territory.society_id] || 'rgba(128, 128, 128, 0.4)';
            
            for (const polygonId of territory.polygon_ids) {
                const polygon = this.mapData.polygons.find(p => p.id === polygonId);
                if (!polygon || !polygon.vertices || polygon.vertices.length < 3) continue;
                
                ctx.beginPath();
                const v = polygon.vertices;
                ctx.moveTo(v[0].x * this.scale + this.offsetX, v[0].y * this.scale + this.offsetY);
                for (let i = 1; i < v.length; i++) {
                    ctx.lineTo(v[i].x * this.scale + this.offsetX, v[i].y * this.scale + this.offsetY);
                }
                ctx.closePath();
                
                ctx.fillStyle = color;
                ctx.fill();
            }
        }
        
        // Draw territory borders
        ctx.strokeStyle = 'rgba(0, 0, 0, 0.6)';
        ctx.lineWidth = 2 / this.zoom;
        
        for (const territory of this.settlementsData.territories) {
            for (const polygonId of territory.polygon_ids) {
                const polygon = this.mapData.polygons.find(p => p.id === polygonId);
                if (!polygon || !polygon.vertices || polygon.vertices.length < 3) continue;
                
                ctx.beginPath();
                const v = polygon.vertices;
                ctx.moveTo(v[0].x * this.scale + this.offsetX, v[0].y * this.scale + this.offsetY);
                for (let i = 1; i < v.length; i++) {
                    ctx.lineTo(v[i].x * this.scale + this.offsetX, v[i].y * this.scale + this.offsetY);
                }
                ctx.closePath();
                ctx.stroke();
            }
        }
        
        // Draw settlement markers
        const markerSize = Math.max(6, 12 * this.zoom);
        
        for (const settlement of this.settlementsData.settlements) {
            if (!settlement.centroid) continue;
            
            const x = settlement.centroid.x * this.scale + this.offsetX;
            const y = settlement.centroid.y * this.scale + this.offsetY;
            
            if (x < 0 || x > this.displayWidth || y < 0 || y > this.displayHeight) continue;
            
            const color = this.societyColors[settlement.society_id] || '#ffffff';
            
            // Draw settlement marker
            ctx.beginPath();
            ctx.arc(x, y, markerSize, 0, Math.PI * 2);
            ctx.fillStyle = color;
            ctx.fill();
            ctx.strokeStyle = 'rgba(255, 255, 255, 0.8)';
            ctx.lineWidth = 2;
            ctx.stroke();
            
            // Draw settlement name if zoomed in enough
            if (this.zoom > 1.2) {
                ctx.font = `${Math.max(10, 12 * this.zoom)}px sans-serif`;
                ctx.fillStyle = 'white';
                ctx.textAlign = 'center';
                ctx.fillText(settlement.name, x, y - markerSize - 4);
            }
        }
    }
    
    generateLegend() {
        // Show key biomes that appear on the map
        const legendItems = [
            { name: 'Ocean', color: BIOME_COLORS[19] },
            { name: 'Tropical Rainforest', color: BIOME_COLORS[0] },
            { name: 'Tropical Savanna', color: BIOME_COLORS[1] },
            { name: 'Desert', color: BIOME_COLORS[3] },
            { name: 'Temperate Rainforest', color: BIOME_COLORS[5] },
            { name: 'Temperate Forest', color: BIOME_COLORS[6] },
            { name: 'Grassland', color: BIOME_COLORS[8] },
            { name: 'Taiga', color: BIOME_COLORS[10] },
            { name: 'Tundra', color: BIOME_COLORS[12] },
            { name: 'Swamp', color: BIOME_COLORS[16] },
            { name: 'Freshwater', color: BIOME_COLORS[14] },
            { name: 'Coastal', color: BIOME_COLORS[21] },
            { name: 'Alpine', color: BIOME_COLORS[23] },
            { name: 'Mountain', color: BIOME_COLORS[24] },
        ];
        
        return legendItems.map(item => `
            <div class="legend-item">
                <div class="legend-color" style="background: rgb(${item.color.r}, ${item.color.g}, ${item.color.b})"></div>
                <span>${item.name}</span>
            </div>
        `).join('');
    }
}

window.MapView = MapView;
