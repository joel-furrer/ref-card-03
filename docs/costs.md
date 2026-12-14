# Cost comparison

**Estimate status: pending.** This preparation phase has no priced Infracost breakdown, usage measurements or AWS bill. The quantities here are configuration inputs and example assumptions for a future comparison. Record the date, region, engine, classes, operating hours and currency with each result. [BBW cost assignment](https://bbwin.gitlab.io/terraform-tutorial/30_terraform/costs/)

## Produce the estimate

Enter `nix develop`, register with Infracost, and set `INFRACOST_API_KEY` privately on the workstation. From the repository root run:

```sh
infracost breakdown --path terraform
infracost breakdown --path terraform --format json --out /tmp/jokedb-costs.json
```

Use a non-secret example configuration for HCL analysis. Inspect any skipped resources or missing usage data. Supply a usage file with `--usage-file` for supported usage quantities. For unmanaged or unsupported lines, record the regional unit price, quantity and source separately. Keep private state, saved plans and credentials out of the submission. [Infracost usage estimates](https://www.infracost.io/docs/features/usage_based_resources/)

| Scenario | Compute assumptions | Other costs and operational effort |
| --- | --- | --- |
| Continuous educational system | Baseline of 730 EC2 and RDS instance-hours per month using the selected x86 EC2 and Single-AZ DB classes | 12 GiB gp3 EBS, 20 GiB gp3 RDS, public IPv4 address-hours, retained backups and traffic. Patch Ubuntu, update the application and test DB restores. |
| Lab sessions only | Example: eight four-hour sessions, or 32 running hours for each instance if stopped between sessions | Multiply only running compute rates by active hours. Storage and retained backups continue. Track actual address allocation and time spent stopping, restarting, refreshing inventory and verifying services. RDS automatically restarts a stopped DB after seven days. |
| Optimized classes | Compare x86 `t3a.micro` against `t3.micro` if both are offered and permitted. For RDS, compare `db.t3.micro` with an available ARM-based `db.t4g.micro` using the same engine, storage and uptime. RDS CPU architecture is independent of the application binary. | Measure memory, latency and burst CPU credits first. Check class availability and credit charges. A cheaper unit rate can still cost more if resizing or performance work is required. |
| Optional EC2 with SQLite | One EC2 instance, same hours, local SQLite, no RDS instance | Include EBS space for the database, consistent backups and recovery labor. EC2 and its disk become the application and database failure boundary. **This scenario does not satisfy the separate RDS data-tier requirement.** |

For each scenario, total the billed EC2 and RDS hours times their respective hourly rates, provisioned storage in GiB-months, backup/snapshot storage beyond allowances, allocated IPv4 address-hours, CPU credits where applicable, and chargeable data transfer in GiB. Record operator hours separately and apply a stated hourly labor rate if a combined cost is required.

Stopping compute can leave EBS, database storage and snapshots billable. The auto-assigned EC2 IPv4 address is normally released on stop and can change on start. A retained public IPv4 allocation can still incur charges. Check internet egress and cross-AZ EC2-to-RDS traffic for the actual placement. Destruction can leave retained snapshots. Credits in a Learner Lab affect the bill and should be reported separately from the architecture's estimated cost. [RDS stop behavior](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/USER_StopInstance.html) · [EC2 instance lifecycle](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/ec2-instance-lifecycle.html)
