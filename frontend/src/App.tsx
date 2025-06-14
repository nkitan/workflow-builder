import React from 'react';
import { Routes, Route, Navigate } from 'react-router-dom';
import { useQuery } from 'react-query';

import Layout from './components/Layout';
import Dashboard from './pages/Dashboard';
import Login from './pages/Login';
import Register from './pages/Register';
import WorkflowEditor from './pages/WorkflowEditor';
import WorkflowList from './pages/WorkflowList';
import IntegrationList from './pages/IntegrationList';
import SubscriptionPlans from './pages/SubscriptionPlans';
import NotFound from './pages/NotFound';
import { getCurrentUser } from './api/auth';
import { useAuthStore } from './stores/authStore';

const App: React.FC = () => {
  const { isAuthenticated, setUser, setIsAuthenticated } = useAuthStore();
  
  // Check if user is authenticated on app load
  useQuery('currentUser', getCurrentUser, {
    onSuccess: (data) => {
      setUser(data);
      setIsAuthenticated(true);
    },
    onError: () => {
      setUser(null);
      setIsAuthenticated(false);
    },
    retry: false,
  });

  return (
    <Routes>
      <Route path="/login" element={isAuthenticated ? <Navigate to="/dashboard" /> : <Login />} />
      <Route path="/register" element={isAuthenticated ? <Navigate to="/dashboard" /> : <Register />} />
      
      <Route path="/" element={<Layout />}>
        <Route index element={isAuthenticated ? <Navigate to="/dashboard" /> : <Navigate to="/login" />} />
        <Route path="dashboard" element={isAuthenticated ? <Dashboard /> : <Navigate to="/login" />} />
        <Route path="workflows" element={isAuthenticated ? <WorkflowList /> : <Navigate to="/login" />} />
        <Route path="workflows/new" element={isAuthenticated ? <WorkflowEditor /> : <Navigate to="/login" />} />
        <Route path="workflows/:id" element={isAuthenticated ? <WorkflowEditor /> : <Navigate to="/login" />} />
        <Route path="integrations" element={isAuthenticated ? <IntegrationList /> : <Navigate to="/login" />} />
        <Route path="subscription" element={isAuthenticated ? <SubscriptionPlans /> : <Navigate to="/login" />} />
        <Route path="*" element={<NotFound />} />
      </Route>
    </Routes>
  );
};

export default App;