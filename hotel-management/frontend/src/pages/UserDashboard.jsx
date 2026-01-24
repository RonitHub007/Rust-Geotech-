import { useState, useEffect } from 'react';
import api from '../utils/api';

const UserDashboard = () => {
    const [hotels, setHotels] = useState([]);
    const [selectedHotel, setSelectedHotel] = useState(null);
    const [rooms, setRooms] = useState([]);
    const [loading, setLoading] = useState(true);
    const [showBookingForm, setShowBookingForm] = useState(false);
    const [error, setError] = useState('');
    const [success, setSuccess] = useState('');

    const [bookingForm, setBookingForm] = useState({
        hotelId: '',
        roomIds: [],
        checkInDate: '',
        checkOutDate: ''
    });

    useEffect(() => {
        fetchHotels();
    }, []);

    const fetchHotels = async () => {
        try {
            const response = await api.get('/hotels');
            setHotels(response.data.hotels);
            setLoading(false);
        } catch (error) {
            setError('Failed to fetch hotels');
            setLoading(false);
        }
    };

    const fetchRoomsByHotel = async (hotelId) => {
        try {
            const response = await api.get(`/rooms/hotel/${hotelId}`);
            setRooms(response.data.rooms);
            setSelectedHotel(hotelId);
        } catch (error) {
            setError('Failed to fetch rooms');
        }
    };

    const handleBookRoom = async (hotelId) => {
        setBookingForm({
            ...bookingForm,
            hotelId,
            roomIds: []
        });
        await fetchRoomsByHotel(hotelId);
        setShowBookingForm(true);
    };

    const handleRoomSelection = (roomId) => {
        const currentRooms = [...bookingForm.roomIds];
        const index = currentRooms.indexOf(roomId);

        if (index > -1) {
            currentRooms.splice(index, 1);
        } else {
            currentRooms.push(roomId);
        }

        setBookingForm({ ...bookingForm, roomIds: currentRooms });
    };

    const handleCreateBooking = async (e) => {
        e.preventDefault();
        setError('');
        setSuccess('');

        if (bookingForm.roomIds.length === 0) {
            setError('Please select at least one room');
            return;
        }

        try {
            await api.post('/bookings', bookingForm);
            setSuccess('Booking created successfully!');
            setShowBookingForm(false);
            setBookingForm({ hotelId: '', roomIds: [], checkInDate: '', checkOutDate: '' });
            fetchRoomsByHotel(selectedHotel);
        } catch (error) {
            setError(error.response?.data?.message || 'Failed to create booking');
        }
    };

    const getMinDate = () => {
        const today = new Date();
        return today.toISOString().split('T')[0];
    };

    if (loading) return <div className="loading">Loading...</div>;

    return (
        <div className="container">
            <div className="page-header">
                <h2>Available Hotels</h2>
            </div>

            {error && <div className="error-message">{error}</div>}
            {success && <div className="success-message">{success}</div>}

            {/* Booking Form Modal */}
            {showBookingForm && (
                <div className="modal-overlay">
                    <div className="modal">
                        <h3>Book Rooms</h3>
                        <form onSubmit={handleCreateBooking}>
                            <div className="form-group">
                                <label>Check-in Date</label>
                                <input
                                    type="date"
                                    value={bookingForm.checkInDate}
                                    onChange={(e) => setBookingForm({ ...bookingForm, checkInDate: e.target.value })}
                                    min={getMinDate()}
                                    required
                                />
                            </div>
                            <div className="form-group">
                                <label>Check-out Date</label>
                                <input
                                    type="date"
                                    value={bookingForm.checkOutDate}
                                    onChange={(e) => setBookingForm({ ...bookingForm, checkOutDate: e.target.value })}
                                    min={bookingForm.checkInDate || getMinDate()}
                                    required
                                />
                            </div>
                            <div className="form-group">
                                <label>Select Rooms (you can select multiple)</label>
                                <div style={{ maxHeight: '200px', overflowY: 'auto', border: '1px solid #ddd', borderRadius: '4px', padding: '10px' }}>
                                    {rooms.filter(room => room.isAvailable).map(room => (
                                        <div key={room._id} style={{ marginBottom: '10px' }}>
                                            <label style={{ display: 'flex', alignItems: 'center', cursor: 'pointer' }}>
                                                <input
                                                    type="checkbox"
                                                    checked={bookingForm.roomIds.includes(room._id)}
                                                    onChange={() => handleRoomSelection(room._id)}
                                                    style={{ marginRight: '10px' }}
                                                />
                                                <span>
                                                    Room {room.roomNumber} - {room.type} - ₹{room.price}/night
                                                </span>
                                            </label>
                                        </div>
                                    ))}
                                </div>
                            </div>
                            <div className="modal-actions">
                                <button type="button" onClick={() => setShowBookingForm(false)} className="btn btn-secondary">
                                    Cancel
                                </button>
                                <button type="submit" className="btn btn-success">
                                    Confirm Booking
                                </button>
                            </div>
                        </form>
                    </div>
                </div>
            )}

            {/* Hotels List */}
            <div className="card-grid">
                {hotels.map(hotel => (
                    <div key={hotel._id} className="card">
                        <h3>{hotel.name}</h3>
                        <p><strong>📍 {hotel.city}</strong></p>
                        <p>{hotel.address}</p>
                        {hotel.description && <p style={{ marginTop: '10px', color: '#666' }}>{hotel.description}</p>}
                        <div className="card-actions">
                            <button
                                onClick={() => fetchRoomsByHotel(hotel._id)}
                                className="btn btn-primary btn-small"
                            >
                                View Rooms
                            </button>
                            <button
                                onClick={() => handleBookRoom(hotel._id)}
                                className="btn btn-success btn-small"
                            >
                                Book Now
                            </button>
                        </div>
                    </div>
                ))}
            </div>

            {hotels.length === 0 && (
                <div className="empty-state">
                    <h3>No hotels available</h3>
                    <p>Please check back later</p>
                </div>
            )}

            {/* Rooms List */}
            {rooms.length > 0 && (
                <div style={{ marginTop: '40px' }}>
                    <h2>Available Rooms</h2>
                    <div className="card-grid">
                        {rooms.map(room => (
                            <div key={room._id} className="card">
                                <h3>Room {room.roomNumber}</h3>
                                <p><strong>Type:</strong> {room.type}</p>
                                <p><strong>Price:</strong> ₹{room.price} per night</p>
                                <p>
                                    <span className={`status-badge ${room.isAvailable ? 'status-available' : 'status-unavailable'}`}>
                                        {room.isAvailable ? 'Available' : 'Not Available'}
                                    </span>
                                </p>
                            </div>
                        ))}
                    </div>
                </div>
            )}
        </div>
    );
};

export default UserDashboard;
