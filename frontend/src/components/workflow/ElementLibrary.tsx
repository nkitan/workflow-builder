import React, { useState } from 'react';

// Mock data for element categories and elements
const categories = [
  'Flow Control',
  'LLM Providers',
  'AI Agents',
  'External Integrations',
  'Communication',
  'Data Processing',
];

const elements = [
  {
    id: 'if-else',
    name: 'If-Else',
    description: 'Conditional branching based on input',
    category: 'Flow Control',
    icon: '🔀',
  },
  {
    id: 'loop',
    name: 'Loop',
    description: 'Iterate over a collection of items',
    category: 'Flow Control',
    icon: '🔄',
  },
  {
    id: 'timer',
    name: 'Timer',
    description: 'Delay execution or schedule recurring tasks',
    category: 'Flow Control',
    icon: '⏱️',
  },
  {
    id: 'openai',
    name: 'OpenAI',
    description: 'Integrate with OpenAI models like GPT-4',
    category: 'LLM Providers',
    icon: '🤖',
  },
  {
    id: 'claude',
    name: 'Claude',
    description: 'Integrate with Anthropic\'s Claude models',
    category: 'LLM Providers',
    icon: '🧠',
  },
  {
    id: 'google',
    name: 'Google AI',
    description: 'Integrate with Google\'s AI models',
    category: 'LLM Providers',
    icon: '🔍',
  },
  {
    id: 'zapier',
    name: 'Zapier',
    description: 'Connect with thousands of apps via Zapier',
    category: 'External Integrations',
    icon: '🔌',
  },
  {
    id: 'n8n',
    name: 'n8n',
    description: 'Integrate with n8n workflows',
    category: 'External Integrations',
    icon: '📊',
  },
  {
    id: 'email',
    name: 'Email',
    description: 'Send and receive emails',
    category: 'Communication',
    icon: '📧',
  },
  {
    id: 'whatsapp',
    name: 'WhatsApp',
    description: 'Send and receive WhatsApp messages',
    category: 'Communication',
    icon: '💬',
  },
];

const ElementLibrary: React.FC = () => {
  const [searchTerm, setSearchTerm] = useState('');
  const [selectedCategory, setSelectedCategory] = useState<string | null>(null);

  const filteredElements = elements.filter((element) => {
    const matchesSearch = element.name.toLowerCase().includes(searchTerm.toLowerCase()) ||
                         element.description.toLowerCase().includes(searchTerm.toLowerCase());
    const matchesCategory = selectedCategory ? element.category === selectedCategory : true;
    return matchesSearch && matchesCategory;
  });

  const onDragStart = (event: React.DragEvent<HTMLDivElement>, elementType: string, elementName: string) => {
    event.dataTransfer.setData('application/reactflow/type', elementType);
    event.dataTransfer.setData('application/reactflow/name', elementName);
    event.dataTransfer.effectAllowed = 'move';
  };

  return (
    <div className="p-4">
      <h2 className="text-lg font-medium text-gray-900 mb-4">Element Library</h2>
      
      <div className="mb-4">
        <input
          type="text"
          placeholder="Search elements..."
          className="w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm focus:outline-none focus:ring-primary-500 focus:border-primary-500 sm:text-sm"
          value={searchTerm}
          onChange={(e) => setSearchTerm(e.target.value)}
        />
      </div>
      
      <div className="mb-4">
        <div className="flex flex-wrap gap-2">
          <button
            className={`px-2 py-1 text-xs rounded-full ${
              selectedCategory === null
                ? 'bg-primary-100 text-primary-800'
                : 'bg-gray-100 text-gray-800 hover:bg-gray-200'
            }`}
            onClick={() => setSelectedCategory(null)}
          >
            All
          </button>
          {categories.map((category) => (
            <button
              key={category}
              className={`px-2 py-1 text-xs rounded-full ${
                selectedCategory === category
                  ? 'bg-primary-100 text-primary-800'
                  : 'bg-gray-100 text-gray-800 hover:bg-gray-200'
              }`}
              onClick={() => setSelectedCategory(category)}
            >
              {category}
            </button>
          ))}
        </div>
      </div>
      
      <div className="space-y-2">
        {filteredElements.map((element) => (
          <div
            key={element.id}
            className="p-2 border border-gray-200 rounded-md bg-white cursor-move hover:border-primary-300 hover:shadow-sm"
            draggable
            onDragStart={(event) => onDragStart(event, element.id, element.name)}
          >
            <div className="flex items-center">
              <span className="text-lg mr-2">{element.icon}</span>
              <div>
                <h3 className="text-sm font-medium text-gray-900">{element.name}</h3>
                <p className="text-xs text-gray-500">{element.description}</p>
              </div>
            </div>
          </div>
        ))}
        
        {filteredElements.length === 0 && (
          <div className="text-center py-4 text-gray-500">
            No elements found. Try adjusting your search or category filter.
          </div>
        )}
      </div>
    </div>
  );
};

export default ElementLibrary;