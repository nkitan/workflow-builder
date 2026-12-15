#!/bin/bash

# Start the database services
echo "Starting database services..."
docker-compose up -d postgres mongodb redis minio

# Wait for services to be ready
echo "Waiting for services to be ready..."
sleep 10

# Create the S3 bucket
echo "Creating S3 bucket..."
# Wait a bit more for MinIO to be fully ready
sleep 5

# Check if MinIO is running
if docker ps | grep -q minio; then
  echo "MinIO is running. Setting up bucket..."
  
  # Create a temporary container with MinIO client to create the bucket
  docker run --rm --network host \
    minio/mc config host add myminio http://localhost:9000 workflow_user workflow_password
  
  docker run --rm --network host \
    minio/mc mb --ignore-existing myminio/workflow-builder
  
  echo "MinIO bucket created successfully."
else
  echo "MinIO is not running. Skipping bucket creation."
fi

echo "Services are running!"
echo "- PostgreSQL: localhost:5432 (workflow_user/workflow_password)"
echo "- MongoDB: localhost:27017 (workflow_user/workflow_password)"
echo "- Redis: localhost:6379"
echo "- MinIO: localhost:9000 (API) and localhost:9001 (Console) (workflow_user/workflow_password)"