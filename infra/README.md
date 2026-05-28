# Deploying The Rift to ECS

## Prerequisites

- AWS CLI configured (`aws configure`)
- Docker installed and running
- An ECR repository for each image (see step 1)

---

## Step 1 — Create ECR repositories

```bash
REGION=us-east-1
ACCOUNT=$(aws sts get-caller-identity --query Account --output text)

aws ecr create-repository --repository-name vulnerable-app-frontend --region $REGION
aws ecr create-repository --repository-name vulnerable-app-backend  --region $REGION
```

---

## Step 2 — Build and push images

```bash
aws ecr get-login-password --region $REGION \
  | docker login --username AWS --password-stdin $ACCOUNT.dkr.ecr.$REGION.amazonaws.com

# From the repo root:
docker build -t vulnerable-app-backend  ./backend
docker build -t vulnerable-app-frontend ./frontend

docker tag vulnerable-app-backend  $ACCOUNT.dkr.ecr.$REGION.amazonaws.com/vulnerable-app-backend:latest
docker tag vulnerable-app-frontend $ACCOUNT.dkr.ecr.$REGION.amazonaws.com/vulnerable-app-frontend:latest

docker push $ACCOUNT.dkr.ecr.$REGION.amazonaws.com/vulnerable-app-backend:latest
docker push $ACCOUNT.dkr.ecr.$REGION.amazonaws.com/vulnerable-app-frontend:latest
```

---

## Step 3 — Create IAM roles

### Execution role (lets ECS pull images and write logs)

```bash
aws iam create-role \
  --role-name rift-execution-role \
  --assume-role-policy-document '{
    "Version": "2012-10-17",
    "Statement": [{
      "Effect": "Allow",
      "Principal": { "Service": "ecs-tasks.amazonaws.com" },
      "Action": "sts:AssumeRole"
    }]
  }'

aws iam attach-role-policy \
  --role-name rift-execution-role \
  --policy-arn arn:aws:iam::aws:policy/service-role/AmazonECSTaskExecutionRolePolicy
```

### Task role — intentionally zero permissions (IMDS mitigation)

This role is what the running containers assume. Attaching no policies means that
even if the SSRF vulnerability (V-016) is used to hit the IMDS endpoint and steal
temporary credentials, those credentials authorise nothing in AWS.

```bash
aws iam create-role \
  --role-name rift-task-role-no-perms \
  --assume-role-policy-document '{
    "Version": "2012-10-17",
    "Statement": [{
      "Effect": "Allow",
      "Principal": { "Service": "ecs-tasks.amazonaws.com" },
      "Action": "sts:AssumeRole"
    }]
  }'

# Deliberately attach NO policies.
```

---

## Step 4 — Create the CloudWatch log group

```bash
aws logs create-log-group --log-group-name /ecs/vulnerable-app --region $REGION
```

---

## Step 5 — Register the task definition

Edit `ecs-task-definition.json` and replace `<ACCOUNT_ID>` and `<REGION>`, then:

```bash
aws ecs register-task-definition \
  --cli-input-json file://infra/ecs-task-definition.json
```

---

## Step 6 — Create an ECS cluster and service

```bash
aws ecs create-cluster --cluster-name vulnerable-app

# Create the service — substitute your subnet and security group IDs.
aws ecs create-service \
  --cluster vulnerable-app \
  --service-name vulnerable-app-svc \
  --task-definition vulnerable-app \
  --desired-count 1 \
  --launch-type FARGATE \
  --network-configuration "awsvpcConfiguration={
    subnets=[<PRIVATE_SUBNET_ID>],
    securityGroups=[<ECS_SECURITY_GROUP_ID>],
    assignPublicIp=DISABLED
  }"
```

---

## Security configuration

### Network isolation (most important control)

```
Internet → ALB (public subnet) → ECS tasks (private subnet)
```

**ALB security group** — inbound:
```
TCP 80 / 443  from  <your-team-CIDR>  # pen-testers only; not 0.0.0.0/0
```

**ECS task security group** — inbound:
```
TCP 80  from  ALB security group ID only
```

Outbound on both can be `0.0.0.0/0` (needed for ECR image pulls and MongoDB
Atlas if used). If you want to restrict outbound too, allow only:
- TCP 443 to ECR (or use a VPC endpoint)
- TCP 27017 to MongoDB's security group

### IMDS access — Fargate handles this automatically

On Fargate, containers cannot reach the EC2 Instance Metadata Service
(`169.254.169.254`) by design. The container network namespace is isolated at
the hypervisor level. **No additional configuration is needed.**

If you ever switch to the EC2 launch type, enforce IMDSv2 with hop-limit 1
on your launch template so the TTL drops to zero before leaving the host:

```json
"MetadataOptions": {
  "HttpTokens": "required",
  "HttpPutResponseHopLimit": 1
}
```

### Secrets in environment variables

`JWT_SECRET=secret` and `MONGODB_URI=mongodb://localhost:27017` are set
directly in the task definition — not in Secrets Manager — because they are
intentionally weak/fake values that are part of the vulnerabilities being
demonstrated (V-001, V-017).

Do **not** put real credentials here. The path traversal endpoint (V-017) can
read `/proc/self/environ` and expose every environment variable to the attacker.

### MongoDB data persistence

The `mongo` sidecar container has no volume mounted, so its data is wiped on
every task restart. This is intentional for a pen-test lab (fresh state per
session). To persist data across restarts, mount an EFS volume:

```json
"mountPoints": [{ "sourceVolume": "mongo-data", "containerPath": "/data/db" }]
```

And add an EFS volume to the task definition. This requires the execution role
to have `elasticfilesystem:ClientMount` permission.
