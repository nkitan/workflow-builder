export interface Integration {
  id: string;
  userId: string;
  name: string;
  integrationType: IntegrationType;
  isActive: boolean;
  metadata?: any;
  createdAt: string;
  updatedAt: string;
}

export enum IntegrationType {
  OpenAI = 'openai',
  Claude = 'claude',
  Google = 'google',
  Zapier = 'zapier',
  N8n = 'n8n',
  Email = 'email',
  WhatsApp = 'whatsapp',
  Custom = 'custom',
}

export interface IntegrationElement {
  id: string;
  name: string;
  description: string;
  category: string;
  integrationType: IntegrationType;
  iconUrl: string;
  inputs: ElementPort[];
  outputs: ElementPort[];
  configSchema: any;
}

export interface ElementPort {
  id: string;
  name: string;
  description: string;
  dataType: string;
  required: boolean;
}