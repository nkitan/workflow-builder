export interface Workflow {
  id: string;
  userId: string;
  name: string;
  description?: string;
  isActive: boolean;
  createdAt: string;
  updatedAt: string;
  definition?: WorkflowDefinition;
}

export interface WorkflowDefinition {
  workflowId: string;
  nodes: Node[];
  edges: Edge[];
  version: number;
  createdAt: string;
}

export interface Node {
  id: string;
  type: string;
  data: NodeData;
  position: Position;
}

export interface NodeData {
  label: string;
  inputs: Port[];
  outputs: Port[];
  config: Record<string, any>;
}

export interface Port {
  id: string;
  name: string;
  dataType: string;
}

export interface Position {
  x: number;
  y: number;
}

export interface Edge {
  id: string;
  source: string;
  sourceHandle: string;
  target: string;
  targetHandle: string;
}

export interface WorkflowExecution {
  id: string;
  workflowId: string;
  status: 'pending' | 'running' | 'completed' | 'failed' | 'cancelled';
  startedAt: string;
  completedAt?: string;
  outputData?: any;
  error?: string;
}export interface Workflow {
  id: string;
  userId: string;
  name: string;
  description?: string;
  isActive: boolean;
  createdAt: string;
  updatedAt: string;
  definition?: WorkflowDefinition;
}

export interface WorkflowDefinition {
  workflowId: string;
  nodes: Node[];
  edges: Edge[];
  version: number;
  createdAt: string;
}

export interface Node {
  id: string;
  type: string;
  data: NodeData;
  position: Position;
}

export interface NodeData {
  label: string;
  inputs: Port[];
  outputs: Port[];
  config: Record<string, any>;
}

export interface Port {
  id: string;
  name: string;
  dataType: string;
}

export interface Position {
  x: number;
  y: number;
}

export interface Edge {
  id: string;
  source: string;
  sourceHandle: string;
  target: string;
  targetHandle: string;
}

export interface WorkflowExecution {
  id: string;
  workflowId: string;
  status: 'pending' | 'running' | 'completed' | 'failed' | 'cancelled';
  startedAt: string;
  completedAt?: string;
  outputData?: any;
  error?: string;
}