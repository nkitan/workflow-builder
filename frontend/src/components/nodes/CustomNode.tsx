import React, { useState } from 'react';
import { Handle, Position, NodeProps } from 'reactflow';

interface Port {
  id: string;
  name: string;
  dataType: string;
}

interface CustomNodeData {
  label: string;
  nodeType: string;
  inputs: Port[];
  outputs: Port[];
  config: Record<string, any>;
}

const CustomNode: React.FC<NodeProps<CustomNodeData>> = ({ data, isConnectable, selected }) => {
  const [isConfigOpen, setIsConfigOpen] = useState(false);

  return (
    <div className={`px-4 py-2 rounded-md bg-white border ${selected ? 'border-primary-500' : 'border-gray-200'}`}>
      <div className="flex items-center justify-between mb-2">
        <div className="font-medium text-sm">{data.label}</div>
        <button
          onClick={() => setIsConfigOpen(!isConfigOpen)}
          className="text-gray-500 hover:text-gray-700"
        >
          <svg xmlns="http://www.w3.org/2000/svg" className="h-4 w-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 6v6m0 0v6m0-6h6m-6 0H6" />
          </svg>
        </button>
      </div>
      
      {/* Input ports */}
      <div className="mb-2">
        {data.inputs.map((input) => (
          <div key={input.id} className="flex items-center my-1">
            <Handle
              type="target"
              position={Position.Left}
              id={input.id}
              isConnectable={isConnectable}
              className="w-3 h-3 bg-blue-500"
            />
            <span className="text-xs ml-2">{input.name}</span>
          </div>
        ))}
      </div>
      
      {/* Output ports */}
      <div>
        {data.outputs.map((output) => (
          <div key={output.id} className="flex items-center justify-end my-1">
            <span className="text-xs mr-2">{output.name}</span>
            <Handle
              type="source"
              position={Position.Right}
              id={output.id}
              isConnectable={isConnectable}
              className="w-3 h-3 bg-green-500"
            />
          </div>
        ))}
      </div>
      
      {/* Configuration panel */}
      {isConfigOpen && (
        <div className="mt-2 pt-2 border-t border-gray-200">
          <h4 className="text-xs font-medium text-gray-500 mb-1">Configuration</h4>
          <div className="text-xs text-gray-700">
            {Object.keys(data.config).length > 0 ? (
              <pre className="text-xs overflow-auto max-h-20">
                {JSON.stringify(data.config, null, 2)}
              </pre>
            ) : (
              <span className="text-gray-400">No configuration</span>
            )}
          </div>
        </div>
      )}
    </div>
  );
};

export default CustomNode;