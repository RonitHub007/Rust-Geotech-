import { Link, useNavigate } from 'react-router-dom';
import { useAuth } from '../context/AuthContext';

const Navbar = () => {
    const { user, logout, isAdmin } = useAuth();
    const navigate = useNavigate();

    const handleLogout = () => {
        logout();
        navigate('/login');
    };

    return (
        <nav className="navbar">
            <div className="navbar-content">
                <h1>🏨 Hotel Management</h1>

                {user && (
                    <div className="navbar-links">
                        {isAdmin ? (
                            <>
                                <Link to="/admin/dashboard">Dashboard</Link>
                                <Link to="/admin/hotels">Hotels</Link>
                                <Link to="/admin/bookings">All Bookings</Link>
                            </>
                        ) : (
                            <>
                                <Link to="/user/dashboard">Hotels</Link>
                                <Link to="/user/bookings">My Bookings</Link>
                            </>
                        )}

                        <div className="navbar-user">
                            <div className="user-info">
                                <div>{user.name}</div>
                                <span className={`role-badge ${user.role}`}>{user.role}</span>
                            </div>
                            <button onClick={handleLogout} className="btn btn-secondary btn-small">
                                Logout
                            </button>
                        </div>
                    </div>
                )}
            </div>
        </nav>
    );
};

export default Navbar;
