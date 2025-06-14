import React, { useState, useCallback, useRef, useEffect } from 'react';
import ReactFlow, {
  ReactFlowProvider,
  addEdge,
  useNodesState,
  useEdgesState,
  Controls,
  Background,
  Connection,
  Edge,
  Node,
  NodeTypes,
  EdgeTypes,
  Panel,
} from 'reactflow';
import 'reactflow/dist/style.css';
import { useParams, useNavigate } from 'react-router-dom';
import { toast } from 'react-toastify';

import CustomNode from '../components/nodes/CustomNode';
import ElementLibrary from '../components/workflow/ElementLibrary';
import WorkflowProperties from '../components/workflow/WorkflowProperties';

// Define custom node types
const nodeTypes: NodeTypes = {
  custom: CustomNode,
};

const WorkflowEditor: React.FC = () => {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const reactFlowWrapper = useRef<HTMLDivElement>(null);
  const [nodes, setNodes, onNodesChange] = useNodesState([]);
  const [edges, setEdges, onEdgesChange] = useEdgesState([]);
  const [reactFlowInstance, setReactFlowInstance] = useState<any>(null);
  const [workflowName, setWorkflowName] = useState('New Workflow');
  const [workflowDescription, setWorkflowDescription] = useState('');
  const [isSaving, setIsSaving] = useState(false);
  const [isLibraryOpen, setIsLibraryOpen] = useState(true);

  // Load workflow data if editing an existing workflow
  useEffect(() => {
    if (id) {
      // TODO: Fetch workflow data from API
      // For now, just set a placeholder name
      setWorkflowName(`Workflow ${id}`);
    }
  }, [id]);

  const onConnect = useCallback(
    (params: Connection) => setEdges((eds) => addEdge(params, eds)),
    [setEdges]
  );

  const onDragOver = useCallback((event: React.DragEvent<HTMLDivElement>) => {
    event.preventDefault();
    event.dataTransfer.dropEffect = 'move';
  }, []);

  const onDrop = useCallback(
    (event: React.DragEvent<HTMLDivElement>) => {
      event.preventDefault();

      const reactFlowBounds = reactFlowWrapper.current?.getBoundingClientRect();
      const elementType = event.dataTransfer.getData('application/reactflow/type');
      const elementName = event.dataTransfer.getData('application/reactflow/name');
      
      if (!elementType || !reactFlowBounds || !reactFlowInstance) {
        return;
      }

      const position = reactFlowInstance.project({
        x: event.clientX - reactFlowBounds.left,
        y: event.clientY - reactFlowBounds.top,
      });

      const newNode: Node = {
        id: `${elementType}-${Date.now()}`,
        type: 'custom',
        position,
        data: { 
          label: elementName,
          nodeType: elementType,
          inputs: [
            { id: 'input-1', name: 'Input 1', dataType: 'any' }
          ],
          outputs: [
            { id: 'output-1', name: 'Output 1', dataType: 'any' }
          ],
          config: {}
        },
      };

      setNodes((nds) => nds.concat(newNode));
    },
    [reactFlowInstance, setNodes]
  );

  const handleSave = async () => {
    setIsSaving(true);
    try {
      // TODO: Save workflow to API
      toast.success('Workflow saved successfully!');
      if (!id) {
        // If this is a new workflow, redirect to the edit page with the new ID
        // For now, just redirect to the workflows list
        navigate('/workflows');
      }
    } catch (error) {
      toast.error('Failed to save workflow');
    } finally {
      setIsSaving(false);
    }
  };

  return (
    <div className="h-[calc(100vh-10rem)]">
      <div className="flex justify-between items-center mb-4">
        <div>
          <h1 className="text-2xl font-bold text-gray-900">{workflowName}</h1>
          <p className="text-sm text-gray-500">{workflowDescription || 'No description'}</p>
        </div>
        <div className="flex space-x-2">
          <button
            onClick={() => setIsLibraryOpen(!isLibraryOpen)}
            className="px-3 py-1 text-sm font-medium text-gray-700 bg-white border border-gray-300 rounded-md shadow-sm hover:bg-gray-50 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-primary-500"
          >
            {isLibraryOpen ? 'Hide Library' : 'Show Library'}
          </button>
          <button
            onClick={handleSave}
            disabled={isSaving}
            className="px-3 py-1 text-sm font-medium text-white bg-primary-600 border border-transparent rounded-md shadow-sm hover:bg-primary-700 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-primary-500 disabled:opacity-50"
          >
            {isSaving ? 'Saving...' : 'Save Workflow'}
          </button>
        </div>
      </div>

      <div className="flex h-full border border-gray-200 rounded-lg overflow-hidden">
        {isLibraryOpen && (
          <div className="w-64 border-r border-gray-200 bg-white overflow-y-auto">
            <ElementLibrary />
          </div>
        )}
        
        <div className="flex-1 flex flex-col">
          <ReactFlowProvider>
            <div className="flex-1" ref={reactFlowWrapper}>
              <ReactFlow
                nodes={nodes}
                edges={edges}
                onNodesChange={onNodesChange}
                onEdgesChange={onEdgesChange}
                onConnect={onConnect}
                onInit={setReactFlowInstance}
                onDrop={onDrop}
                onDragOver={onDragOver}
                nodeTypes={nodeTypes}
                fitView
              >
                <Controls />
                <Background color="#f0f0f0" gap={16} />
                <Panel position="top-right">
                  <WorkflowProperties
                    name={workflowName}
                    description={workflowDescription}
                    onNameChange={setWorkflowName}
                    onDescriptionChange={setWorkflowDescription}
                  />
                </Panel>
              </ReactFlow>
            </div>
          </ReactFlowProvider>
        </div>
      </div>
    </div>
  );
};

export default WorkflowEditor;