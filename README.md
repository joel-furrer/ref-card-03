# Architecture Ref. Card 03

Spring Boot application with MariaDB.

## Local development with Docker

Clone the repository:

```sh
git clone https://gitlab.com/bbwrl/m346-ref-card-03.git
cd m346-ref-card-03
```

Start the application and database:

```sh
docker compose up --build
```

Application:

```text
http://localhost:8080
```

Stop:

```sh
docker compose down
```

## Deployment with MAAS, Cloud-Init and Ansible

### 1. Enter the Nix development environment

```sh
nix develop
```

### 2. Create two VMs in MAAS

* One VM for the Spring Boot application
* One VM for MariaDB

Use:

* `cloud-init/app.yaml` for the application VM
* `cloud-init/db.yaml` for the database VM

**Important:** Add your own public SSH key to both Cloud-Init files before deploying the VMs.

Do not add your private SSH key.

### 3. Configure Ansible inventory

After both VMs are ready, get their IP addresses and update:

```text
ansible/inventory/hosts
```

Example:

```ini
[app]
app1 ansible_host=192.168.74.252

[db]
db1 ansible_host=192.168.74.254

[all:vars]
ansible_user=ansible
```

### 4. Test the Ansible connection

```sh
cd ansible
ansible-inventory --graph
ansible all -m ansible.builtin.ping
```

Both VMs must return:

```text
"ping": "pong"
```

### 5. Build the application

Go back to the project root:

```sh
cd ..
mvn package -DskipTests
```

This creates:

```text
target/architecture-refcard-03-0.0.1-SNAPSHOT.jar
```

### 6. Deploy with Ansible

```sh
cd ansible
ansible-playbook playbooks/site.yml
```

The playbook:

* Configures MariaDB on `db1`
* Installs Java on `app1`
* Copies the Spring Boot JAR to `app1`
* Configures the database connection
* Creates and starts the systemd service

### 7. Access the application

Open:

```text
http://<APP_VM_IP>:8080
```

Example:

```text
http://192.168.74.252:8080
```
