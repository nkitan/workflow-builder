import React, { useState } from 'react';

interface WorkflowPropertiesProps {
  name: string;
  description: string;
  onNameChange: (name: string) => void;
  onDescriptionChange: (description: string) => void;
}

const WorkflowProperties: React.FC<WorkflowPropertiesProps> = ({
  name,
  description,
  onNameChange,
  onDescriptionChange,
}) => {
  const [isOpen, setIsOpen] = useState(false);
  const [localName, setLocalName] = useState(name);
  const [localDescription, setLocalDescription] = useState(description);

  const handleSave = () => {
    onNameChange(localName);
    onDescriptionChange(localDescription);
    setIsOpen(false);
  };

  return (
    <div className="bg-white border border-gray-200 rounded-md shadow-sm">
      <button
        onClick={() => setIsOpen(!isOpen)}
        className="w-full px-4 py-2 text-sm font-medium text-gray-700 hover:bg-gray-50 flex items-center justify-between"
      >
        <span>Workflow Properties</span>
        <svg
          xmlns="http://www.w3.org/2000/svg"
          className={`h-4 w-4 transition-transform ${isOpen ? 'transform rotate-180' : ''}`}
          fill="none"
          viewBox="0 0 24 24"
          stroke="currentColor"
        >
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 9l-7 7-7-7" />
        </svg>
      </button>
      
      {isOpen && (
        <div className="p-4 border-t border-gray-200">
          <div className="mb-4">
            <label htmlFor="workflow-name" className="block text-sm font-medium text-gray-700 mb-1">
              Name
            </label>
            <input
              type="text"
              id="workflow-name"
              className="w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm focus:outline-none focus:ring-primary-500 focus:border-primary-500 sm:text-sm"
              value={localName}
              onChange={(e) => setLocalName(e.target.value)}
            />
          </div>
          
          <div className="mb-4">
            <label htmlFor="workflow-description" className="block text-sm font-medium text-gray-700 mb-1">
              Description
            </label>
            <textarea
              id="workflow-description"
              rows={3}
              className="w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm focus:outline-none focus:ring-primary-500 focus:border-primary-500 sm:text-sm"
              value={localDescription}
              onChange={(e) => setLocalDescription(e.target.value)}
            />
          </div>
          
          <div className="flex justify-end">
            <button
              onClick={handleSave}
              className="px-3 py-1 text-sm font-medium text-white bg-primary-600 border border-transparent rounded-md shadow-sm hover:bg-primary-700 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-primary-500"
            >
              Save
            </button>
          </div>
        </div>
      )}
    </div>
  );
};

export default WorkflowProperties;