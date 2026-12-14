# AWS Learner Lab deployment

This runbook starts at the repository root on an x86-64 Linux workstation with Nix and flakes enabled. The local checks need no AWS account. Run the deployment sections only in the activated Learner Lab. Use a fresh local state for this topology. If a previous deployment exists, back up its state and database and review a separate transition before applying resource replacements.

## How the root module works

The BBW exercise uses OpenTofu. HashiCorp changed future Terraform releases from MPL 2.0 to the Business Source License in 2023. OpenTofu forked the MPL-licensed code and continues as an open-source project. Both tools use HCL, provider schemas and a dependency graph. This project uses the `tofu` CLI, the official HashiCorp AWS provider and the committed OpenTofu provider lock. [OpenTofu FAQ](https://opentofu.org/faq/) · [BBW introduction](https://bbwin.gitlab.io/terraform-tutorial/30_terraform/)

| HCL | What it demonstrates |
| --- | --- |
| `versions.tf`, `providers.tf`, `variables.tf` | Provider and CLI constraints, typed inputs, validation, regional provider configuration and shared tags. |
| `network.tf` | Resources create a VPC, internet gateway, three subnets, two route tables and their associations. A data source reads available standard AZs. `count` and `cidrsubnet` place private /24s at offsets 10 and 11. Only the public /24 at offset 0 has a route to the internet. |
| `security.tf` | Stateful security groups filter connections. EC2 accepts 80 from the internet and 22 from the administrator CIDR. RDS accepts 3306 only from instances carrying the EC2 security group. Security groups match packet addresses and ports; they cannot translate a destination port. Nginx listens on 80 and makes a new connection to 127.0.0.1:8080. |
| `compute.tf` | A data source discovers Canonical's latest Jammy AMD64 HVM/EBS image unless an explicit AMI is supplied. EC2 references the subnet, SSH public key and security group. These references determine provisioning order. The encrypted root disk, IMDSv2 and loopback application listener limit exposure. |
| `database.tf` | Encrypted, Single-AZ RDS MariaDB. A DB subnet group spans two AZs because regional RDS requires placement options across AZs even for a single running instance. The private route table has only local routing. Neither a NAT gateway nor an internet-facing database is needed. |
| `outputs.tf` | OpenTofu supplies the address, login user and database metadata to the inventory generator. Credentials remain separate. |

Security groups and the SSH key pair use generated name prefixes so `create_before_destroy` can create replacements without collisions. EC2 ignores AMI drift after creation. To upgrade, set a reviewed `ami_id`, plan with `-replace=aws_instance.app -out=job2do`, inspect the replacement and apply the saved plan. Regenerate inventory and redeploy afterward. A custom AMI can change the SSH user; the provided configuration playbook targets Ubuntu 22.04 x86-64. Another OS needs its own bootstrap tasks. [BBW three-tier exercise](https://bbwin.gitlab.io/terraform-tutorial/30_terraform/tier3app/) · [AWS RDS subnet groups](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/USER_VPC.WorkingWithRDSInstanceinaVPC.html)

## 1. Prepare the workstation

```sh
nix develop
umask 077
tofu -chdir=terraform fmt -check -recursive
tofu -chdir=terraform init -backend=false
tofu -chdir=terraform validate
tofu -chdir=terraform test
(cd ansible && ansible-playbook -i inventory/example.yml --syntax-check playbooks/site.yml)
(cd ansible && ANSIBLE_INVENTORY=inventory/example.yml ansible-lint --offline playbooks/site.yml)
```

The infrastructure test uses a mocked provider and a synthetic public key. Its plan assertions run without AWS. The pinned Ansible distribution in the shell includes `ansible.mysql`. Outside that shell, install the controller dependency with `ansible-galaxy collection install -r ansible/requirements.yml`.

## 2. Start the lab and verify the account

Start AWS Academy Learner Lab. In **AWS Details → AWS CLI → Show**, copy the current access key, secret key and session token into the `[learner]` profile of `~/.aws/credentials` outside the checkout. Protect the file with mode 0600. Refresh all three values when the session expires. OpenTofu and the AWS CLI use the standard credential chain.

```sh
export AWS_PROFILE=learner AWS_REGION=us-west-2 AWS_DEFAULT_REGION=us-west-2
aws sts get-caller-identity
aws ec2 describe-availability-zones --filters Name=state,Values=available Name=zone-type,Values=availability-zone --query 'AvailabilityZones[].ZoneName'
aws ec2 describe-instance-type-offerings --location-type availability-zone --filters Name=instance-type,Values=t3.micro --query 'InstanceTypeOfferings[].Location'
aws ec2 describe-images --owners 099720109477 --filters \
  'Name=name,Values=ubuntu/images/hvm-ssd/ubuntu-jammy-22.04-amd64-server-*' \
  Name=architecture,Values=x86_64 Name=virtualization-type,Values=hvm Name=root-device-type,Values=ebs \
  --query 'sort_by(Images,&CreationDate)[-1].[ImageId,Name]'
aws rds describe-db-engine-versions --engine mariadb \
  --query "DBEngineVersions[?starts_with(EngineVersion, '11.4.')].EngineVersion"
aws rds describe-orderable-db-instance-options --engine mariadb --db-instance-class db.t3.micro \
  --query "OrderableDBInstanceOptions[?StorageType=='gp3' && starts_with(EngineVersion, '11.4.')].[EngineVersion,MinStorageSize,SupportsStorageEncryption,AvailabilityZones[].Name]"
```

Check the returned account, approved region, two AZs, EC2 offerings in the public subnet's AZ, encrypted 20 GiB gp3 support, engine/class combination, quotas and lab permissions. A listing does not guarantee available capacity or permission to launch. Adjust `aws_region`, `ami_id`, instance classes or engine version when the lab requires it. The tutorial's t2.micro is another candidate only if offered. RDS identifier, DNS address and public IPv4 are assigned during provisioning.

## 3. Configure, plan and review

Copy `terraform/terraform.tfvars.example` to `terraform/terraform.tfvars`. Enter your administrator public IPv4 CIDR, usually a /32, and the path to an existing public SSH key. The matching private key stays on the workstation. If necessary set `ssh_user` and the selected AMI. Use a password manager for two different passwords. The RDS master password must meet the rules in `variables.tf`. Use a single-line application password of at least 12 characters.

```sh
read -rsp 'RDS admin password: ' TF_VAR_db_password; echo
read -rsp 'JokeDB account password: ' JOKEDB_DB_PASSWORD; echo
export TF_VAR_db_password JOKEDB_DB_PASSWORD
cd terraform
tofu init
tofu fmt -check -recursive
tofu validate
tofu plan -out=job2do
tofu show job2do
```

Check the actions, AMI, region, public ports, RDS privacy, snapshots and cost assumptions. Local state maps resource addresses to the actual AWS IDs. It is required for subsequent changes and destruction. The sensitive flag redacts normal display, but **local state, backups and the saved plan can contain the plaintext RDS password**. Keep them private and backed up securely. Work from a single authoritative state. Avoid `tofu show -json` in public logs.

Once the plan is approved, apply that exact file and return to the root:

```sh
tofu apply job2do
cd ..
scripts/inventory
```

The generator reads `tofu output -json`, selects only the needed fields and atomically writes `ansible/inventory/aws.yml`. Refresh inventory if EC2's auto-assigned address changes. After out-of-band changes, review and apply a refresh-only plan first so outputs reflect the actual instance.

## 4. Package and configure EC2

Choose the exact reviewed Git commit (or check out a reviewed release tag first). Build its x86-64 Nix closure on the workstation. Private repository access stays on the workstation. The server receives the package and dependencies over SSH. It does not clone the repository or compile Rust.

```sh
REV=$(git rev-parse HEAD)
JOKEDB_RELEASE_DIR=$(scripts/package "$REV")
export JOKEDB_RELEASE_DIR
web_ip=$(tofu -chdir=terraform output -raw web_public_ip)
ssh_user=$(tofu -chdir=terraform output -raw ssh_user)
ssh -i ~/.ssh/id_ed25519 "$ssh_user@$web_ip" true
(cd ansible && ansible-playbook -i inventory/aws.yml --private-key ~/.ssh/id_ed25519 playbooks/site.yml)
```

Use the private key corresponding to your configured public key. Verify the first SSH host fingerprint against a trusted lab/EC2 console source before accepting it. Host key checking stays enabled. Run the same playbook again to check idempotence. Record both recaps. Package selection is a local GC root during export. On EC2, Ansible imports the closure as root and links the active store path under `/nix/var/nix/gcroots/jokedb`. Changing this link notifies systemd. A previous revision can be re-exported and redeployed if its application remains compatible with the database schema.

On Jammy the playbook installs the signed Ubuntu `nix-bin` and `nix-setup-systemd` packages at the explicit version in the playbook, enables the daemon socket and flakes, and installs Nginx and PyMySQL. Check the pinned package version is still offered by the Ubuntu archive used by the selected AMI. The service runs as `jokedb` with a systemd-managed state directory and a root-owned 0600 environment file. Only the schema-scoped application account reaches that file. The RDS admin password is used briefly by a redacted Ansible task. Both the account-provisioning connection and SQLx verify the RDS hostname with Amazon's CA bundle. The bundle checksum is pinned; review and update it when Amazon rotates the published bundle. [Amazon RDS TLS and CA bundles](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/UsingWithRDS.SSL.html)

## 5. Collect deployment evidence

```sh
web_url=$(tofu -chdir=terraform output -raw web_url)
curl -fsS "$web_url/healthz"
curl -fsS "$web_url/api/v1/jokes" | jq length
```

Open the URL in a browser, create a distinctive joke and record its ID. Restart `jokedb.service` on EC2, then retrieve the same joke through `GET /api/v1/jokes/{id}`. Edit and delete the test joke. The playbook checks systemd, direct liveness, proxied liveness and a database-backed API read. Use `journalctl -u jokedb` for diagnosis. Avoid publishing credential files or full environments. Save sanitized outputs and screenshots of the actual application, subnet placement and RDS settings. Public HTTP with unauthenticated changes is for this exercise. Use HTTPS and appropriate access control for a production exposure.

Calculate and record the four scenarios before teardown. [Cost worksheet](../docs/costs.md)

## 6. Tear down deliberately

The default `final_snapshot_identifier = null` permits permanent database deletion without a final snapshot. Export required data first. To retain a final snapshot, set a unique valid identifier, review and apply that configuration change **before** planning destruction. Confirm the change in state. Retained snapshots incur storage costs until removed.

```sh
cd terraform
tofu plan -destroy -out=destroy-plan
tofu show destroy-plan
# After review, verification of the account and approval of the data loss:
tofu apply destroy-plan
tofu state list
cd ..
unset TF_VAR_db_password JOKEDB_DB_PASSWORD
```

Confirm that EC2, EBS, RDS, networking and any intentionally retained snapshots match the teardown decision in the lab account. Keep state until cleanup is verified, then handle plans, backups and credentials according to their sensitivity. Ending the Learner Lab session alone is insufficient evidence of teardown.

## Submission checklist

- [ ] Rust source, SQLite and MariaDB migrations, tests and committed dependency locks.
- [ ] OpenTofu root module, provider lock and mocked validation.
- [ ] Ansible playbook, inventory generation and pinned package workflow.
- [ ] Architecture diagram, README and saved-plan explanation.
- [ ] Actual AWS deployment, repeat playbook run, browser and persistence evidence.
- [ ] Dated cost calculations for four scenarios, assumptions and operating effort.
- [ ] Sanitized teardown evidence and a record of any retained snapshots.
- [ ] Create the required GitLab project manually and upload the reviewed source and evidence.
- [ ] Invite the teacher with **Maintainer** permissions or higher and verify access.

GitHub remains the application source. GitLab project creation, membership and final submission are manual. [BBW submission requirements](https://bbwin.gitlab.io/terraform-tutorial/30_terraform/result/)
