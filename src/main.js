const { invoke } = window.__TAURI__.core;

// Helper to check if Tauri is ready
async function ensureTauriReady() {
    if (!window.__TAURI__) {
        throw new Error('Tauri is not available. Please make sure the app is running properly.');
    }
    return true;
}

// State
let currentReadingId = null;
let readingToDelete = null;
let bpChart = null;
let pulseChart = null;
let currentPage = 1;
let itemsPerPage = 15;

// DOM Elements
let readingsView;
let readingFormView;
let configView;
let statsView;
let readingsContainer;
let readingForm;
let configForm;
let deleteModal;

// Helper Functions
function formatDateTime(dateString) {
    const date = new Date(dateString);
    return date.toLocaleString('en-US', {
        month: 'short',
        day: 'numeric',
        year: 'numeric',
        hour: 'numeric',
        minute: '2-digit',
        hour12: true
    });
}

function formatDateTimeForInput(dateString) {
    const date = new Date(dateString);
    const year = date.getFullYear();
    const month = String(date.getMonth() + 1).padStart(2, '0');
    const day = String(date.getDate()).padStart(2, '0');
    const hours = String(date.getHours()).padStart(2, '0');
    const minutes = String(date.getMinutes()).padStart(2, '0');
    return `${year}-${month}-${day}T${hours}:${minutes}`;
}

function getBloodPressureStatus(systolic, diastolic) {
    if (systolic < 120 && diastolic < 80) {
        return 'status-normal';
    } else if (systolic < 130 && diastolic < 80) {
        return 'status-elevated';
    } else {
        return 'status-high';
    }
}

function createCompactTable(readings) {
    const table = document.createElement('div');
    table.className = 'compact-readings-table';

    let tableHTML = `
        <div class="compact-table-header">
            <div class="compact-col-date">Date & Time</div>
            <div class="compact-col-bp">Blood Pressure (Sys/Dia)</div>
            <div class="compact-col-pulse">Heart Rate (bpm)</div>
            <div class="compact-col-actions">Actions</div>
        </div>
    `;

    readings.forEach(reading => {
        const status = getBloodPressureStatus(reading.systolic, reading.diastolic);
        const statusClass = `compact-status ${status}`;

        tableHTML += `
            <div class="compact-table-row">
                <div class="compact-col-date">${formatDateTime(reading.timestamp)}</div>
                <div class="compact-col-bp">
                    <span class="${statusClass}">${reading.systolic}/${reading.diastolic}</span>
                    ${reading.note ? '<span class="has-note" title="Has note">📝</span>' : ''}
                </div>
                <div class="compact-col-pulse">${reading.pulse} bpm</div>
                <div class="compact-col-actions">
                    <button class="compact-btn edit-btn" data-id="${reading.id}" title="Edit">✏️</button>
                    <button class="compact-btn delete-btn" data-id="${reading.id}" title="Delete">🗑️</button>
                </div>
            </div>
        `;
    });

    table.innerHTML = tableHTML;

    // Add event listeners
    table.querySelectorAll('.edit-btn').forEach(btn => {
        btn.addEventListener('click', () => editReading(btn.dataset.id));
    });

    table.querySelectorAll('.delete-btn').forEach(btn => {
        btn.addEventListener('click', () => showDeleteModal(btn.dataset.id));
    });

    return table;
}

function createEmptyState() {
    const emptyState = document.createElement('div');
    emptyState.className = 'empty-state';
    emptyState.innerHTML = `
    <h3>No readings yet</h3>
    <p>Start tracking your blood pressure by adding your first reading.</p>
    <button id="add-first-reading-btn">+ Add Your First Reading</button>
  `;

    emptyState.querySelector('#add-first-reading-btn').addEventListener('click', showAddForm);

    return emptyState;
}

// View Management
function showReadingsView() {
    readingsView.classList.remove('hidden');
    readingFormView.classList.add('hidden');
    configView.classList.add('hidden');
    statsView.classList.add('hidden');

    // Update nav button states
    document.getElementById('view-readings-btn').classList.add('active');
    document.getElementById('view-readings-btn').classList.remove('secondary');
    document.getElementById('view-stats-btn').classList.remove('active');
    document.getElementById('view-stats-btn').classList.add('secondary');
    document.getElementById('view-config-btn').classList.remove('active');
    document.getElementById('view-config-btn').classList.add('secondary');

    loadReadings();
}

function showConfigView() {
    readingsView.classList.add('hidden');
    readingFormView.classList.add('hidden');
    configView.classList.remove('hidden');
    statsView.classList.add('hidden');

    // Update nav button states
    document.getElementById('view-readings-btn').classList.remove('active');
    document.getElementById('view-readings-btn').classList.add('secondary');
    document.getElementById('view-stats-btn').classList.remove('active');
    document.getElementById('view-stats-btn').classList.add('secondary');
    document.getElementById('view-config-btn').classList.add('active');
    document.getElementById('view-config-btn').classList.remove('secondary');

    loadConfig();
}

async function showStatsView() {
    readingsView.classList.add('hidden');
    readingFormView.classList.add('hidden');
    configView.classList.add('hidden');
    statsView.classList.remove('hidden');

    // Update nav button states
    document.getElementById('view-readings-btn').classList.remove('active');
    document.getElementById('view-readings-btn').classList.add('secondary');
    document.getElementById('view-stats-btn').classList.add('active');
    document.getElementById('view-stats-btn').classList.remove('secondary');
    document.getElementById('view-config-btn').classList.remove('active');
    document.getElementById('view-config-btn').classList.add('secondary');

    // Load config to set the checkbox state
    try {
        const config = await invoke('get_config');
        if (config) {
            document.getElementById('show-ideal-ranges').checked = config.show_ideal_ranges || false;
        }
    } catch (error) {
        console.log('No config found, defaulting to unchecked');
        document.getElementById('show-ideal-ranges').checked = false;
    }

    loadStats();
}

function showAddForm() {
    currentReadingId = null;
    document.getElementById('form-title').textContent = 'Add Reading';
    document.getElementById('reading-id').value = '';
    readingForm.reset();

    // Set current time as default
    const now = new Date();
    document.getElementById('timestamp').value = formatDateTimeForInput(now.toISOString());

    readingsView.classList.add('hidden');
    readingFormView.classList.remove('hidden');
    configView.classList.add('hidden');
    statsView.classList.add('hidden');
}

async function editReading(id) {
    try {
        const reading = await invoke('get_reading', { id });

        currentReadingId = id;
        document.getElementById('form-title').textContent = 'Edit Reading';
        document.getElementById('reading-id').value = id;
        document.getElementById('systolic').value = reading.systolic;
        document.getElementById('diastolic').value = reading.diastolic;
        document.getElementById('pulse').value = reading.pulse;
        document.getElementById('timestamp').value = formatDateTimeForInput(reading.timestamp);
        document.getElementById('note').value = reading.note || '';

        readingsView.classList.add('hidden');
        readingFormView.classList.remove('hidden');
        configView.classList.add('hidden');
        statsView.classList.add('hidden');
    } catch (error) {
        console.error('Error loading reading:', error);
        alert('Failed to load reading: ' + error);
    }
}

function showDeleteModal(id) {
    readingToDelete = id;
    deleteModal.classList.remove('hidden');
}

function hideDeleteModal() {
    readingToDelete = null;
    deleteModal.classList.add('hidden');
}

// Data Operations
async function loadReadings() {
    try {
        const readings = await invoke('get_all_readings');

        readingsContainer.innerHTML = '';

        if (readings.length === 0) {
            readingsContainer.appendChild(createEmptyState());
            document.getElementById('pagination-controls').classList.add('hidden');
        } else {
            // Compact table view with pagination
            const totalPages = Math.ceil(readings.length / itemsPerPage);
            const startIdx = (currentPage - 1) * itemsPerPage;
            const endIdx = startIdx + itemsPerPage;
            const paginatedReadings = readings.slice(startIdx, endIdx);

            readingsContainer.appendChild(createCompactTable(paginatedReadings));

            // Update pagination controls
            updatePaginationControls(currentPage, totalPages);
            document.getElementById('pagination-controls').classList.remove('hidden');
        }
    } catch (error) {
        console.error('Error loading readings:', error);
        readingsContainer.innerHTML = `<div class="empty-state"><p>Error loading readings: ${error}</p></div>`;
        document.getElementById('pagination-controls').classList.add('hidden');
    }
}

function updatePaginationControls(page, totalPages) {
    document.getElementById('page-info').textContent = `Page ${page} of ${totalPages}`;
    document.getElementById('prev-page-btn').disabled = page <= 1;
    document.getElementById('next-page-btn').disabled = page >= totalPages;
}

function nextPage() {
    currentPage++;
    loadReadings();
}

function prevPage() {
    if (currentPage > 1) {
        currentPage--;
        loadReadings();
    }
}

async function saveReading(event) {
    event.preventDefault();

    const systolic = parseInt(document.getElementById('systolic').value);
    const diastolic = parseInt(document.getElementById('diastolic').value);
    const pulse = parseInt(document.getElementById('pulse').value);
    const timestamp = new Date(document.getElementById('timestamp').value).toISOString();
    const note = document.getElementById('note').value.trim() || null;

    console.log('Attempting to save reading:', { systolic, diastolic, pulse, timestamp, note });

    try {
        await ensureTauriReady();

        if (currentReadingId) {
            // Update existing reading
            console.log('Updating reading:', currentReadingId);
            await invoke('update_reading', {
                id: currentReadingId,
                systolic,
                diastolic,
                pulse,
                timestamp,
                note
            });
        } else {
            // Add new reading
            console.log('Adding new reading');
            await invoke('add_reading', {
                systolic,
                diastolic,
                pulse,
                timestamp,
                note
            });
        }

        console.log('Reading saved successfully');
        showReadingsView();
    } catch (error) {
        console.error('Error saving reading:', error);
        console.error('Error details:', JSON.stringify(error));
        const errorMsg = error.toString().includes('not found')
            ? 'Unable to save reading. The app may still be initializing. Please try again in a moment.'
            : `Failed to save reading: ${error}`;
        alert(errorMsg);
    }
}

async function deleteReading() {
    if (!readingToDelete) return;

    try {
        await invoke('delete_reading', { id: readingToDelete });
        hideDeleteModal();
        loadReadings();
    } catch (error) {
        console.error('Error deleting reading:', error);
        alert('Failed to delete reading: ' + error);
    }
}

// Config Operations
async function loadConfig() {
    try {
        const config = await invoke('get_config');

        if (config) {
            document.getElementById('config-height').value = config.height;
            document.getElementById('config-height-unit').value = config.height_unit;
            document.getElementById('config-weight').value = config.weight;
            document.getElementById('config-weight-unit').value = config.weight_unit;
            document.getElementById('config-age').value = config.age;
            document.getElementById('config-gender').value = config.gender;

            // Set the ideal ranges toggle (defaults to false)
            const showIdealRanges = config.show_ideal_ranges || false;
            document.getElementById('show-ideal-ranges').checked = showIdealRanges;
        }
    } catch (error) {
        console.error('Error loading config:', error);
        // It's okay if there's no config yet
    }
}

async function saveConfig(event) {
    event.preventDefault();

    const height = parseFloat(document.getElementById('config-height').value);
    const heightUnit = document.getElementById('config-height-unit').value;
    const weight = parseFloat(document.getElementById('config-weight').value);
    const weightUnit = document.getElementById('config-weight-unit').value;
    const age = parseInt(document.getElementById('config-age').value);
    const gender = document.getElementById('config-gender').value;
    const showIdealRanges = document.getElementById('show-ideal-ranges').checked;

    try {
        await invoke('save_config', {
            config: {
                height,
                height_unit: heightUnit,
                weight,
                weight_unit: weightUnit,
                age,
                gender,
                show_ideal_ranges: showIdealRanges
            }
        });

        alert('Settings saved successfully!');
        showReadingsView();
    } catch (error) {
        console.error('Error saving config:', error);
        alert('Failed to save settings: ' + error);
    }
}

// Stats Operations
async function loadStats() {
    try {
        const allReadings = await invoke('get_all_readings');
        const dateRange = parseInt(document.getElementById('date-range-filter').value);

        // Filter readings by date range
        let readings = allReadings;
        if (dateRange !== 'all') {
            const cutoffDate = new Date();
            cutoffDate.setDate(cutoffDate.getDate() - dateRange);
            readings = allReadings.filter(r => new Date(r.timestamp) >= cutoffDate);
        }

        if (readings.length === 0) {
            updateStatsUI([], allReadings.length);
            return;
        }

        updateStatsUI(readings, allReadings.length);
        updateCharts(readings);
    } catch (error) {
        console.error('Error loading stats:', error);
    }
}

function updateStatsUI(readings, totalCount) {
    if (readings.length === 0) {
        document.getElementById('avg-systolic').textContent = '--';
        document.getElementById('avg-diastolic').textContent = '--';
        document.getElementById('avg-pulse').textContent = '--';
        document.getElementById('total-readings').textContent = totalCount;
        document.getElementById('min-systolic').textContent = '--';
        document.getElementById('max-systolic').textContent = '--';
        document.getElementById('min-diastolic').textContent = '--';
        document.getElementById('max-diastolic').textContent = '--';
        document.getElementById('min-pulse').textContent = '--';
        document.getElementById('max-pulse').textContent = '--';

        // Reset time period stats
        updateTimePeriodStats(readings);
        return;
    }

    // Calculate averages
    const avgSystolic = Math.round(readings.reduce((sum, r) => sum + r.systolic, 0) / readings.length);
    const avgDiastolic = Math.round(readings.reduce((sum, r) => sum + r.diastolic, 0) / readings.length);
    const avgPulse = Math.round(readings.reduce((sum, r) => sum + r.pulse, 0) / readings.length);

    // Calculate min/max
    const systolicValues = readings.map(r => r.systolic);
    const diastolicValues = readings.map(r => r.diastolic);
    const pulseValues = readings.map(r => r.pulse);

    const minSystolic = Math.min(...systolicValues);
    const maxSystolic = Math.max(...systolicValues);
    const minDiastolic = Math.min(...diastolicValues);
    const maxDiastolic = Math.max(...diastolicValues);
    const minPulse = Math.min(...pulseValues);
    const maxPulse = Math.max(...pulseValues);

    // Update UI
    document.getElementById('avg-systolic').textContent = avgSystolic;
    document.getElementById('avg-diastolic').textContent = avgDiastolic;
    document.getElementById('avg-pulse').textContent = avgPulse;
    document.getElementById('total-readings').textContent = totalCount;

    document.getElementById('min-systolic').textContent = minSystolic;
    document.getElementById('max-systolic').textContent = maxSystolic;
    document.getElementById('min-diastolic').textContent = minDiastolic;
    document.getElementById('max-diastolic').textContent = maxDiastolic;
    document.getElementById('min-pulse').textContent = minPulse;
    document.getElementById('max-pulse').textContent = maxPulse;

    // Update time period stats
    updateTimePeriodStats(readings);
}

// Helper function to determine time period based on hour
function getTimePeriod(hour) {
    // Morning: 4am-11am (4-10 inclusive)
    if (hour >= 4 && hour < 11) {
        return 'morning';
    }
    // Daytime: 11am-5pm (11-16 inclusive)
    else if (hour >= 11 && hour < 17) {
        return 'daytime';
    }
    // Evening: 5pm-4am (17-23 and 0-3)
    else {
        return 'evening';
    }
}

// Calculate and update time period statistics
function updateTimePeriodStats(readings) {
    const timePeriods = {
        morning: { systolic: [], diastolic: [], pulse: [] },
        daytime: { systolic: [], diastolic: [], pulse: [] },
        evening: { systolic: [], diastolic: [], pulse: [] }
    };

    // Group readings by time period
    readings.forEach(reading => {
        const date = new Date(reading.timestamp);
        const hour = date.getHours();
        const period = getTimePeriod(hour);

        timePeriods[period].systolic.push(reading.systolic);
        timePeriods[period].diastolic.push(reading.diastolic);
        timePeriods[period].pulse.push(reading.pulse);
    });

    // Calculate and display averages for each period
    ['morning', 'daytime', 'evening'].forEach(period => {
        const data = timePeriods[period];
        const count = data.systolic.length;

        if (count === 0) {
            document.getElementById(`${period}-systolic`).textContent = '--';
            document.getElementById(`${period}-diastolic`).textContent = '--';
            document.getElementById(`${period}-pulse`).textContent = '--';
            document.getElementById(`${period}-count`).textContent = '0 readings';
        } else {
            const avgSystolic = Math.round(data.systolic.reduce((sum, val) => sum + val, 0) / count);
            const avgDiastolic = Math.round(data.diastolic.reduce((sum, val) => sum + val, 0) / count);
            const avgPulse = Math.round(data.pulse.reduce((sum, val) => sum + val, 0) / count);

            document.getElementById(`${period}-systolic`).textContent = avgSystolic;
            document.getElementById(`${period}-diastolic`).textContent = avgDiastolic;
            document.getElementById(`${period}-pulse`).textContent = avgPulse;
            document.getElementById(`${period}-count`).textContent = `${count} reading${count !== 1 ? 's' : ''}`;
        }
    });
}

// Get ideal ranges from Rust backend (based on user's age and gender from config)
async function getIdealRanges() {
    try {
        const ranges = await invoke('get_ideal_ranges');
        console.log('Ideal ranges from backend:', ranges);
        return {
            systolicRange: ranges.systolic_range,
            diastolicRange: ranges.diastolic_range,
            pulseRange: ranges.pulse_range
        };
    } catch (error) {
        console.error('Error getting ideal ranges:', error);
        // Fallback to default ranges if backend fails
        return {
            systolicRange: { min: 90, max: 120 },
            diastolicRange: { min: 60, max: 80 },
            pulseRange: { min: 60, max: 100 }
        };
    }
}

async function updateCharts(readings) {
    // Get user config for ideal ranges
    let userConfig = null;
    try {
        userConfig = await invoke('get_config');
    } catch (error) {
        console.log('No user config found, using default ranges');
    }

    // Check if ideal ranges should be shown
    // Read directly from checkbox state if on stats view, otherwise from config
    const checkbox = document.getElementById('show-ideal-ranges');
    const showIdealRanges = checkbox ? checkbox.checked : (userConfig?.show_ideal_ranges || false);

    console.log('Show ideal ranges:', showIdealRanges);
    console.log('Checkbox checked:', checkbox?.checked);
    console.log('Config show_ideal_ranges:', userConfig?.show_ideal_ranges);

    // Get ideal ranges from backend (automatically uses user's age and gender from config)
    const idealRanges = await getIdealRanges();

    // Sort by timestamp ascending for charts
    const sortedReadings = [...readings].sort((a, b) =>
        new Date(a.timestamp) - new Date(b.timestamp)
    );

    const labels = sortedReadings.map(r => {
        const date = new Date(r.timestamp);
        return date.toLocaleDateString('en-US', { month: 'short', day: 'numeric' });
    });

    const systolicData = sortedReadings.map(r => r.systolic);
    const diastolicData = sortedReadings.map(r => r.diastolic);
    const pulseData = sortedReadings.map(r => r.pulse);

    // Shared hover index for synchronized highlighting
    let sharedHoverIndex = null;

    // Plugin to draw labels on reference lines
    const referenceLabelPlugin = {
        id: 'referenceLabels',
        afterDatasetsDraw(chart) {
            const ctx = chart.ctx;
            const yScale = chart.scales.y;
            const xScale = chart.scales.x;

            ctx.save();
            ctx.font = '11px sans-serif';
            ctx.textAlign = 'left';
            ctx.textBaseline = 'middle';

            // Draw labels for each reference line dataset (skip actual data datasets)
            chart.data.datasets.forEach((dataset, index) => {
                // Skip datasets that don't have a label starting with specific keywords
                // This works for both BP chart (2 data lines) and Pulse chart (1 data line)
                const isReferenceLine = dataset.label &&
                    (dataset.label.startsWith('Sys ') ||
                        dataset.label.startsWith('Dia ') ||
                        dataset.label.startsWith('Pulse M'));

                if (!isReferenceLine) return;

                const meta = chart.getDatasetMeta(index);
                if (!meta.hidden && dataset.data.length > 0) {
                    const value = dataset.data[0];
                    const y = yScale.getPixelForValue(value);
                    const x = xScale.left + 5; // 5px padding from left edge

                    // Set color to match the line
                    ctx.fillStyle = dataset.borderColor;

                    // Draw label text
                    if (dataset.label) {
                        ctx.fillText(dataset.label, x, y - 8);
                    }
                }
            });

            ctx.restore();
        }
    };

    // Crosshair plugin for synchronized vertical line
    const crosshairPlugin = {
        id: 'crosshair',
        afterDatasetsDraw(chart) {
            if (sharedHoverIndex !== null) {
                const ctx = chart.ctx;
                const meta = chart.getDatasetMeta(0);

                if (meta.data[sharedHoverIndex]) {
                    const x = meta.data[sharedHoverIndex].x;
                    const topY = chart.scales.y.top;
                    const bottomY = chart.scales.y.bottom;

                    // Draw vertical line
                    ctx.save();
                    ctx.beginPath();
                    ctx.moveTo(x, topY);
                    ctx.lineTo(x, bottomY);
                    ctx.lineWidth = 1;
                    ctx.strokeStyle = '#14b8a6';
                    ctx.setLineDash([5, 5]);
                    ctx.stroke();
                    ctx.restore();
                }
            }
        },
        afterEvent(chart, args) {
            const event = args.event;

            if (event.type === 'mousemove') {
                const points = chart.getElementsAtEventForMode(
                    event,
                    'index',
                    { intersect: false },
                    false
                );

                if (points.length > 0) {
                    const newIndex = points[0].index;
                    if (sharedHoverIndex !== newIndex) {
                        sharedHoverIndex = newIndex;

                        // Update both charts to show tooltips and crosshair
                        if (bpChart) {
                            bpChart.tooltip.setActiveElements(
                                bpChart.data.datasets.map((dataset, datasetIndex) => ({
                                    datasetIndex,
                                    index: sharedHoverIndex
                                })),
                                { x: 0, y: 0 }
                            );
                            bpChart.update('none');
                        }

                        if (pulseChart) {
                            pulseChart.tooltip.setActiveElements(
                                [{
                                    datasetIndex: 0,
                                    index: sharedHoverIndex
                                }],
                                { x: 0, y: 0 }
                            );
                            pulseChart.update('none');
                        }
                    }
                } else {
                    if (sharedHoverIndex !== null) {
                        sharedHoverIndex = null;
                        if (bpChart) {
                            bpChart.tooltip.setActiveElements([], { x: 0, y: 0 });
                            bpChart.update('none');
                        }
                        if (pulseChart) {
                            pulseChart.tooltip.setActiveElements([], { x: 0, y: 0 });
                            pulseChart.update('none');
                        }
                    }
                }
            } else if (event.type === 'mouseout') {
                if (sharedHoverIndex !== null) {
                    sharedHoverIndex = null;
                    if (bpChart) {
                        bpChart.tooltip.setActiveElements([], { x: 0, y: 0 });
                        bpChart.update('none');
                    }
                    if (pulseChart) {
                        pulseChart.tooltip.setActiveElements([], { x: 0, y: 0 });
                        pulseChart.update('none');
                    }
                }
            }
        }
    };

    // Chart configuration
    const chartOptions = {
        responsive: true,
        maintainAspectRatio: false,
        interaction: {
            mode: 'index',
            intersect: false,
        },
        plugins: {
            legend: {
                labels: {
                    color: '#e6f1ef',
                    filter: function (item, chart) {
                        // Only show actual data lines (first 2 datasets), hide all reference lines
                        return item.datasetIndex < 2;
                    }
                }
            },
            tooltip: {
                enabled: true,
                mode: 'index',
                intersect: false,
                filter: function (tooltipItem) {
                    // Only show actual data (datasets 0 and 1), not reference lines
                    return tooltipItem.datasetIndex < 2;
                }
            }
        },
        scales: {
            x: {
                ticks: { color: '#9fb0b8' },
                grid: { color: '#1f2d36' }
            },
            y: {
                ticks: { color: '#9fb0b8' },
                grid: { color: '#1f2d36' },
                suggestedMin: Math.min(idealRanges.diastolicRange.min - 10, ...systolicData, ...diastolicData) - 5,
                suggestedMax: Math.max(idealRanges.systolicRange.max + 10, ...systolicData, ...diastolicData) + 5
            }
        }
    };

    // Blood Pressure Chart
    const bpCtx = document.getElementById('bp-chart').getContext('2d');
    if (bpChart) {
        bpChart.destroy();
    }
    bpChart = new Chart(bpCtx, {
        type: 'line',
        data: {
            labels: labels,
            datasets: [
                {
                    label: 'Systolic',
                    data: systolicData,
                    borderColor: '#ef4444',      // Red for systolic (higher pressure)
                    backgroundColor: 'rgba(239, 68, 68, 0.1)',
                    borderWidth: 2,
                    pointRadius: 4,
                    pointHoverRadius: 6,
                    tension: 0.3,
                    order: 1
                },
                {
                    label: 'Diastolic',
                    data: diastolicData,
                    borderColor: '#3b82f6',      // Blue for diastolic (lower pressure)
                    backgroundColor: 'rgba(59, 130, 246, 0.1)',
                    borderWidth: 2,
                    pointRadius: 4,
                    pointHoverRadius: 6,
                    tension: 0.3,
                    order: 1
                },
                // Conditionally add reference lines based on showIdealRanges
                ...(showIdealRanges ? [
                    // Systolic reference lines (red tones with long dashes)
                    {
                        label: 'Sys Max: ' + idealRanges.systolicRange.max,
                        data: Array(labels.length).fill(idealRanges.systolicRange.max),
                        borderColor: 'rgba(248, 113, 113, 0.7)',  // Light red for systolic upper
                        borderWidth: 2,
                        borderDash: [15, 3],  // Long dashes for systolic
                        pointRadius: 0,
                        fill: false,
                        order: 2
                    },
                    {
                        label: 'Sys Min: ' + idealRanges.systolicRange.min,
                        data: Array(labels.length).fill(idealRanges.systolicRange.min),
                        borderColor: 'rgba(252, 165, 165, 0.7)',  // Lighter red for systolic lower
                        borderWidth: 2,
                        borderDash: [15, 3],  // Long dashes for systolic
                        pointRadius: 0,
                        fill: false,
                        order: 2
                    },
                    // Diastolic reference lines (blue tones with short dashes)
                    {
                        label: 'Dia Max: ' + idealRanges.diastolicRange.max,
                        data: Array(labels.length).fill(idealRanges.diastolicRange.max),
                        borderColor: 'rgba(96, 165, 250, 0.7)',  // Light blue for diastolic upper
                        borderWidth: 2,
                        borderDash: [5, 5],  // Short dashes for diastolic
                        pointRadius: 0,
                        fill: false,
                        order: 2
                    },
                    {
                        label: 'Dia Min: ' + idealRanges.diastolicRange.min,
                        data: Array(labels.length).fill(idealRanges.diastolicRange.min),
                        borderColor: 'rgba(147, 197, 253, 0.7)',  // Lighter blue for diastolic lower
                        borderWidth: 2,
                        borderDash: [5, 5],  // Short dashes for diastolic
                        pointRadius: 0,
                        fill: false,
                        order: 2
                    }
                ] : [])
            ]
        },
        options: chartOptions,
        plugins: [crosshairPlugin, referenceLabelPlugin]
    });

    // Pulse Chart options (only show first dataset in tooltip and legend)
    const pulseChartOptions = {
        ...chartOptions,
        plugins: {
            ...chartOptions.plugins,
            legend: {
                labels: {
                    color: '#e6f1ef',
                    filter: function (item, chart) {
                        // Only show actual pulse data (first dataset), hide reference lines
                        return item.datasetIndex === 0;
                    }
                }
            },
            tooltip: {
                enabled: true,
                mode: 'index',
                intersect: false,
                filter: function (tooltipItem) {
                    // Only show actual pulse data (dataset 0), not reference lines
                    return tooltipItem.datasetIndex === 0;
                }
            }
        },
        scales: {
            ...chartOptions.scales,
            y: {
                ...chartOptions.scales.y,
                suggestedMin: Math.min(idealRanges.pulseRange.min - 10, ...pulseData) - 5,
                suggestedMax: Math.max(idealRanges.pulseRange.max + 10, ...pulseData) + 5
            }
        }
    };

    // Pulse Chart
    const pulseCtx = document.getElementById('pulse-chart').getContext('2d');
    if (pulseChart) {
        pulseChart.destroy();
    }
    pulseChart = new Chart(pulseCtx, {
        type: 'line',
        data: {
            labels: labels,
            datasets: [
                {
                    label: 'Pulse (bpm)',
                    data: pulseData,
                    borderColor: '#10b981',      // Green for pulse
                    backgroundColor: 'rgba(16, 185, 129, 0.1)',
                    borderWidth: 2,
                    pointRadius: 4,
                    pointHoverRadius: 6,
                    tension: 0.3,
                    order: 1
                },
                // Conditionally add pulse reference lines based on showIdealRanges
                ...(showIdealRanges ? [
                    // Pulse reference lines (green tones with dotted pattern)
                    {
                        label: 'Pulse Max: ' + idealRanges.pulseRange.max,
                        data: Array(labels.length).fill(idealRanges.pulseRange.max),
                        borderColor: 'rgba(52, 211, 153, 0.7)',  // Light green for upper
                        borderWidth: 2,
                        borderDash: [2, 3],  // Dotted pattern for pulse
                        pointRadius: 0,
                        fill: false,
                        order: 2
                    },
                    {
                        label: 'Pulse Min: ' + idealRanges.pulseRange.min,
                        data: Array(labels.length).fill(idealRanges.pulseRange.min),
                        borderColor: 'rgba(110, 231, 183, 0.7)',  // Lighter green for lower
                        borderWidth: 2,
                        borderDash: [2, 3],  // Dotted pattern for pulse
                        pointRadius: 0,
                        fill: false,
                        order: 2
                    }
                ] : [])
            ]
        },
        options: pulseChartOptions,
        plugins: [crosshairPlugin, referenceLabelPlugin]
    });
}

// Export Functions
async function exportToCSV() {
    try {
        // Check if running on Android using user agent
        const isAndroid = /Android/i.test(navigator.userAgent);

        // Android saves directly to Downloads with auto-generated filename
        if (isAndroid) {
            // Generate a default filename
            const now = new Date();
            const timestamp = now.toISOString().split('T')[0] + '_' +
                now.toTimeString().split(' ')[0].replace(/:/g, '');
            const defaultName = `blood-pressure-readings-${timestamp}.csv`;

            // Ask user to confirm or edit the filename
            const fileName = window.prompt(
                'Export will save to Downloads folder.\n\nFilename:',
                defaultName
            );

            if (!fileName || fileName.trim() === '') {
                return; // User cancelled or entered empty name
            }

            // Ensure .csv extension
            const finalName = fileName.trim().endsWith('.csv') ? fileName.trim() : fileName.trim() + '.csv';

            const result = await invoke('export_to_csv_android', { fileName: finalName });
            alert(result);
            return;
        }

        // Desktop platforms use file picker
        const { save } = window.__TAURI__.dialog;

        // Open save dialog
        const filePath = await save({
            defaultPath: `blood-pressure-readings-${new Date().toISOString().split('T')[0]}.csv`,
            filters: [{
                name: 'CSV File',
                extensions: ['csv']
            }]
        });

        if (!filePath) {
            return; // User cancelled
        }

        // Call Rust command to export
        const result = await invoke('export_to_csv', { filePath });
        alert(result);
    } catch (error) {
        console.error('Error exporting to CSV:', error);
        alert('Failed to export to CSV: ' + error);
    }
}

async function exportToPDF() {
    try {
        // Check if running on Android using user agent
        const isAndroid = /Android/i.test(navigator.userAgent);

        // Get all readings and calculate stats to pass to backend
        const allReadings = await invoke('get_all_readings');
        const dateRange = parseInt(document.getElementById('date-range-filter').value);

        // Filter readings by current date range selection
        let readings = allReadings;
        if (dateRange !== 'all') {
            const cutoffDate = new Date();
            cutoffDate.setDate(cutoffDate.getDate() - dateRange);
            readings = allReadings.filter(r => new Date(r.timestamp) >= cutoffDate);
        }

        // Calculate time period stats
        const timePeriods = {
            morning: { systolic: [], diastolic: [], pulse: [] },
            daytime: { systolic: [], diastolic: [], pulse: [] },
            evening: { systolic: [], diastolic: [], pulse: [] }
        };

        readings.forEach(reading => {
            const date = new Date(reading.timestamp);
            const hour = date.getHours();
            const period = getTimePeriod(hour);

            timePeriods[period].systolic.push(reading.systolic);
            timePeriods[period].diastolic.push(reading.diastolic);
            timePeriods[period].pulse.push(reading.pulse);
        });

        // Calculate averages for each period
        const periodStats = {};
        ['morning', 'daytime', 'evening'].forEach(period => {
            const data = timePeriods[period];
            const count = data.systolic.length;

            if (count > 0) {
                periodStats[period] = {
                    systolic: Math.round(data.systolic.reduce((sum, val) => sum + val, 0) / count),
                    diastolic: Math.round(data.diastolic.reduce((sum, val) => sum + val, 0) / count),
                    pulse: Math.round(data.pulse.reduce((sum, val) => sum + val, 0) / count),
                    count: count
                };
            } else {
                periodStats[period] = null;
            }
        });

        // Android saves directly to Downloads with auto-generated filename
        if (isAndroid) {
            // Generate a default filename
            const now = new Date();
            const timestamp = now.toISOString().split('T')[0] + '_' +
                now.toTimeString().split(' ')[0].replace(/:/g, '');
            const defaultName = `blood-pressure-report-${timestamp}.pdf`;

            // Ask user to confirm or edit the filename
            const fileName = window.prompt(
                'Export will save to Downloads folder.\n\nFilename:',
                defaultName
            );

            if (!fileName || fileName.trim() === '') {
                return; // User cancelled or entered empty name
            }

            // Ensure .pdf extension
            const finalName = fileName.trim().endsWith('.pdf') ? fileName.trim() : fileName.trim() + '.pdf';

            const result = await invoke('export_to_pdf_android', {
                fileName: finalName,
                periodStats: periodStats
            });
            alert(result);
            return;
        }

        // Desktop platforms use file picker
        const { save } = window.__TAURI__.dialog;

        // Open save dialog
        const filePath = await save({
            defaultPath: `blood-pressure-report-${new Date().toISOString().split('T')[0]}.pdf`,
            filters: [{
                name: 'PDF File',
                extensions: ['pdf']
            }]
        });

        if (!filePath) {
            return; // User cancelled
        }

        // Call Rust command to export with period stats
        const result = await invoke('export_to_pdf', {
            filePath: filePath,
            periodStats: periodStats
        });
        alert(result);
    } catch (error) {
        console.error('Error exporting to PDF:', error);
        alert('Failed to export to PDF: ' + error);
    }
}

// Export all data
async function exportAllData() {
    try {
        // Check if running on Android using user agent
        const isAndroid = /Android/i.test(navigator.userAgent);

        if (isAndroid) {
            // Generate a default filename
            const now = new Date();
            const timestamp = now.toISOString().split('T')[0] + '_' +
                now.toTimeString().split(' ')[0].replace(/:/g, '');
            const defaultName = `bp-backup-${timestamp}.json`;

            // Ask user to confirm or edit the filename
            const fileName = window.prompt(
                'Export will save to Downloads folder.\n\nFilename:',
                defaultName
            );

            if (!fileName || fileName.trim() === '') {
                return; // User cancelled or entered empty name
            }

            // Ensure .json extension
            const finalName = fileName.trim().endsWith('.json') ? fileName.trim() : fileName.trim() + '.json';

            // Call Android-specific export
            const result = await invoke('export_data_android', { fileName: finalName });
            alert(result);
            return;
        }

        // Desktop platforms use file picker
        const { save } = window.__TAURI__.dialog;

        // Open save dialog
        const filePath = await save({
            defaultPath: `bp-backup-${new Date().toISOString().split('T')[0]}.json`,
            filters: [{
                name: 'JSON File',
                extensions: ['json']
            }]
        });

        if (!filePath) {
            return; // User cancelled
        }

        // Call Rust command to export
        const result = await invoke('export_data', { filePath });
        alert(result);
    } catch (error) {
        console.error('Error exporting data:', error);
        alert('Failed to export data: ' + error);
    }
}

// Import all data
let isImporting = false;
let pendingImportPath = null; // desktop path or android file object reference

function showImportConfirm(onConfirm) {
    const modal = document.getElementById('import-confirm-modal');
    modal.classList.remove('hidden');
    const cancelBtn = document.getElementById('cancel-import-btn');
    const confirmBtn = document.getElementById('confirm-import-btn');

    const cleanup = () => {
        modal.classList.add('hidden');
        cancelBtn.removeEventListener('click', handleCancel);
        confirmBtn.removeEventListener('click', handleConfirm);
    };
    const handleCancel = () => {
        pendingImportPath = null;
        isImporting = false;
        cleanup();
    };
    const handleConfirm = async () => {
        cleanup();
        await onConfirm();
    };
    cancelBtn.addEventListener('click', handleCancel, { once: true });
    confirmBtn.addEventListener('click', handleConfirm, { once: true });
}

async function importAllData() {
    if (isImporting) return;
    isImporting = true;

    const isAndroid = /Android/i.test(navigator.userAgent);

    if (isAndroid) {
        // Create chooser first, then confirm with custom modal before processing
        const input = document.createElement('input');
        input.type = 'file';
        input.accept = '.json';
        input.addEventListener('change', () => {
            const file = input.files[0];
            if (!file) { isImporting = false; input.remove(); return; }
            pendingImportPath = file; // store file object
            showImportConfirm(async () => {
                try {
                    const jsonContent = await pendingImportPath.text();
                    const result = await invoke('import_data_android', { jsonContent });
                    alert(result);
                    setTimeout(() => { loadReadings(); loadConfig(); }, 100);
                } catch (e) {
                    console.error('Import failed:', e);
                    alert('Failed to import data: ' + e);
                } finally {
                    pendingImportPath = null;
                    isImporting = false;
                    input.remove();
                }
            });
        }, { once: true });
        input.click();
        return;
    }

    // Desktop
    try {
        const { open } = window.__TAURI__.dialog;
        const filePath = await open({
            filters: [{ name: 'JSON File', extensions: ['json'] }]
        });
        if (!filePath) { isImporting = false; return; }
        pendingImportPath = filePath;
        showImportConfirm(async () => {
            try {
                const result = await invoke('import_data', { filePath: pendingImportPath });
                alert(result);
                setTimeout(() => { loadReadings(); loadConfig(); }, 100);
            } catch (e) {
                console.error('Import failed:', e);
                alert('Failed to import data: ' + e);
            } finally {
                pendingImportPath = null;
                isImporting = false;
            }
        });
    } catch (error) {
        console.error('Error selecting file:', error);
        alert('Failed to start import: ' + error);
        isImporting = false;
    }
}

// Initialize
window.addEventListener("DOMContentLoaded", () => {
    // Get DOM elements
    readingsView = document.getElementById('readings-view');
    readingFormView = document.getElementById('reading-form-view');
    configView = document.getElementById('config-view');
    statsView = document.getElementById('stats-view');
    readingsContainer = document.getElementById('readings-container');
    readingForm = document.getElementById('reading-form');
    configForm = document.getElementById('config-form');
    deleteModal = document.getElementById('delete-modal');

    // Event listeners - Navigation
    document.getElementById('view-readings-btn').addEventListener('click', showReadingsView);
    document.getElementById('view-stats-btn').addEventListener('click', showStatsView);
    document.getElementById('view-config-btn').addEventListener('click', showConfigView);
    document.getElementById('add-reading-btn').addEventListener('click', showAddForm);

    // Event listeners - Pagination
    document.getElementById('prev-page-btn').addEventListener('click', prevPage);
    document.getElementById('next-page-btn').addEventListener('click', nextPage);

    // Event listeners - Export
    document.getElementById('export-csv-btn').addEventListener('click', exportToCSV);
    document.getElementById('export-pdf-btn').addEventListener('click', exportToPDF);

    // Event listeners - Data Management
    document.getElementById('export-data-btn').addEventListener('click', exportAllData);
    document.getElementById('import-data-btn').addEventListener('click', importAllData);

    // Event listeners - Reading Form
    readingForm.addEventListener('submit', saveReading);
    document.getElementById('cancel-btn').addEventListener('click', showReadingsView);

    // Event listeners - Config Form
    configForm.addEventListener('submit', saveConfig);
    document.getElementById('config-cancel-btn').addEventListener('click', showReadingsView);

    // Event listeners - Stats
    document.getElementById('date-range-filter').addEventListener('change', loadStats);

    // Event listener for ideal ranges toggle
    document.getElementById('show-ideal-ranges').addEventListener('change', async (event) => {
        const showIdealRanges = event.target.checked;

        // Save the preference to config
        try {
            const config = await invoke('get_config');
            if (config) {
                await invoke('save_config', {
                    config: {
                        height: config.height,
                        height_unit: config.height_unit,
                        weight: config.weight,
                        weight_unit: config.weight_unit,
                        age: config.age,
                        gender: config.gender,
                        show_ideal_ranges: showIdealRanges
                    }
                });
            }
        } catch (error) {
            console.error('Error saving ideal ranges preference:', error);
        }

        // Reload the charts to reflect the change
        loadStats();
    });

    // Event listeners - Delete Modal
    document.getElementById('cancel-delete-btn').addEventListener('click', hideDeleteModal);
    document.getElementById('confirm-delete-btn').addEventListener('click', deleteReading);

    // Load initial data
    loadReadings();
});
