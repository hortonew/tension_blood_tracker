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

function createReadingCard(reading) {
    const status = getBloodPressureStatus(reading.systolic, reading.diastolic);

    const card = document.createElement('div');
    card.className = 'reading-card';
    card.innerHTML = `
    <div class="reading-header">
      <div class="reading-timestamp">${formatDateTime(reading.timestamp)}</div>
      <div class="reading-actions">
        <button class="secondary edit-btn" data-id="${reading.id}">Edit</button>
        <button class="danger delete-btn" data-id="${reading.id}">Delete</button>
      </div>
    </div>
    
    <div class="reading-values">
      <div class="reading-value">
        <div class="reading-value-label">Systolic</div>
        <div class="reading-value-number ${status}">
          ${reading.systolic}<span class="reading-value-unit">mmHg</span>
        </div>
      </div>
      
      <div class="reading-value">
        <div class="reading-value-label">Diastolic</div>
        <div class="reading-value-number ${status}">
          ${reading.diastolic}<span class="reading-value-unit">mmHg</span>
        </div>
      </div>
      
      <div class="reading-value">
        <div class="reading-value-label">Pulse</div>
        <div class="reading-value-number">
          ${reading.pulse}<span class="reading-value-unit">bpm</span>
        </div>
      </div>
    </div>
    
    ${reading.note ? `<div class="reading-note">${reading.note}</div>` : ''}
  `;

    // Add event listeners
    card.querySelector('.edit-btn').addEventListener('click', () => editReading(reading.id));
    card.querySelector('.delete-btn').addEventListener('click', () => showDeleteModal(reading.id));

    return card;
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
    loadReadings();
}

function showConfigView() {
    readingsView.classList.add('hidden');
    readingFormView.classList.add('hidden');
    configView.classList.remove('hidden');
    statsView.classList.add('hidden');
    loadConfig();
}

function showStatsView() {
    readingsView.classList.add('hidden');
    readingFormView.classList.add('hidden');
    configView.classList.add('hidden');
    statsView.classList.remove('hidden');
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
        } else {
            readings.forEach(reading => {
                readingsContainer.appendChild(createReadingCard(reading));
            });
        }
    } catch (error) {
        console.error('Error loading readings:', error);
        readingsContainer.innerHTML = `<div class="empty-state"><p>Error loading readings: ${error}</p></div>`;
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

    try {
        await invoke('save_config', {
            height,
            heightUnit,
            weight,
            weightUnit,
            age,
            gender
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
}

function updateCharts(readings) {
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

    // Chart configuration
    const chartOptions = {
        responsive: true,
        maintainAspectRatio: false,
        plugins: {
            legend: {
                labels: {
                    color: '#e6f1ef'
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
                grid: { color: '#1f2d36' }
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
                    borderColor: '#14b8a6',
                    backgroundColor: 'rgba(20, 184, 166, 0.1)',
                    tension: 0.3
                },
                {
                    label: 'Diastolic',
                    data: diastolicData,
                    borderColor: '#0d9488',
                    backgroundColor: 'rgba(13, 148, 136, 0.1)',
                    tension: 0.3
                }
            ]
        },
        options: chartOptions
    });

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
                    borderColor: '#14b8a6',
                    backgroundColor: 'rgba(20, 184, 166, 0.1)',
                    tension: 0.3
                }
            ]
        },
        options: chartOptions
    });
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

    // Event listeners - Reading Form
    readingForm.addEventListener('submit', saveReading);
    document.getElementById('cancel-btn').addEventListener('click', showReadingsView);

    // Event listeners - Config Form
    configForm.addEventListener('submit', saveConfig);
    document.getElementById('config-cancel-btn').addEventListener('click', showReadingsView);

    // Event listeners - Stats
    document.getElementById('date-range-filter').addEventListener('change', loadStats);

    // Event listeners - Delete Modal
    document.getElementById('cancel-delete-btn').addEventListener('click', hideDeleteModal);
    document.getElementById('confirm-delete-btn').addEventListener('click', deleteReading);

    // Load initial data
    loadReadings();
});
