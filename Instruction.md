# Git Instructions

Use the following commands in your terminal to initialize the repository and push your project to the `master` branch of your existing `leaf-chat` repository.

## Prerequisites

Ensure you are in the project root directory:
`/home/hasan/Programming/Rust/LeafChat/Leaf-Chat`

## Step-by-Step Commands

### 1. Initialize Git
Since this folder is not yet a git repository, initialize it:

```bash
git init
```

### 2. Rename Default Branch to Master
Ensure your local branch is named `master` (modern git uses `main` by default, but you requested `master`):

```bash
git checkout -b master
```

### 3. Add Remote Repository
Link this local repository to your remote GitHub repository.
**Replace `<YOUR_USERNAME>` with your actual GitHub username** (likely `hasan-psl` based on your config):

```bash
git remote add origin https://github.com/<YOUR_USERNAME>/leaf-chat.git
```

### 4. Stage and Commit Files
Add all files to the staging area and create the first commit:

```bash
git add .
git commit -m "Initial commit of Leaf Chat Rust version"
```

### 5. Push to Master
Push your changes to the `master` branch on the remote repository.

```bash
git push -u origin master
```

> **Note**: If the `master` branch already exists on the remote and has different history (files), the push might fail. If you want to **overwrite** whatever is currently on the remote `master` branch with this new project, use the force flag:
>
> ```bash
> git push -u origin master --force
> ```
