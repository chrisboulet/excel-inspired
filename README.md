# Excel Clone - Rust + Leptos

Un clone d'Excel haute performance construit avec Rust et Leptos, compilé en WebAssembly.

## Fonctionnalités

- ✅ **Grille virtuelle** - Gestion efficace de millions de cellules
- ✅ **Formules** - Support des formules avec évaluation en temps réel
- ✅ **Copier/Coller** - Copie de cellules et plages
- ✅ **Fill Down** - Remplissage rapide vers le bas (Ctrl+D)
- ✅ **Tri** - Tri ascendant/descendant multi-colonnes avec Polars
- ✅ **Navigation clavier** - Flèches, Tab, Enter
- ✅ **Édition inline** - Double-clic pour éditer

## Architecture

```
excel_inspired/
├── excel-core/          # Logique métier en Rust
│   ├── cell.rs         # Types de cellules et adresses
│   ├── spreadsheet.rs  # Gestion de la feuille de calcul
│   ├── formula.rs      # Moteur de formules
│   └── selection.rs    # Gestion des sélections
├── excel-frontend/      # Interface Leptos/WASM
│   ├── app.rs          # Composant principal
│   └── components/     # Composants UI
│       ├── grid.rs     # Grille virtuelle
│       └── cell.rs     # Cellule individuelle
```

## Stack Technique

- **Rust** - Performance native
- **Leptos** - Framework réactif moderne
- **WebAssembly** - Performance dans le navigateur
- **Polars** - Manipulation de données ultra-rapide
- **evalexpr** - Évaluation d'expressions

## Installation

### Prérequis

- Rust 1.75+
- wasm-pack
- Un serveur web local

### Build

```bash
# Installer les dépendances
cargo build

# Compiler en WASM
chmod +x build.sh
./build.sh

# Lancer le serveur
python3 -m http.server 8000
```

Ouvrir http://localhost:8000 dans votre navigateur.

## Utilisation

### Raccourcis clavier

- **Flèches** - Navigation entre cellules
- **Tab** - Cellule suivante
- **Enter** - Cellule du dessous
- **Double-clic** - Éditer une cellule
- **Escape** - Annuler l'édition

### Formules

Les formules commencent par `=` :

```
=A1+B1
=A1*2
=SUM(A1:A10)  // À implémenter
```

## Développement

### Structure des données

- `CellValue` - Enum pour Number, Text, Formula, Boolean, Error
- `CellAddress` - Position (row, col) avec conversion A1
- `Spreadsheet` - HashMap de cellules avec formules

### Ajout de fonctionnalités

1. **Nouvelles formules** - Étendre `formula.rs`
2. **Styles** - Ajouter dans `CellStyle`
3. **Import/Export** - Utiliser `calamine` et `rust-xlsxwriter`

## Roadmap

- [ ] Formules avancées (SUM, AVERAGE, IF)
- [ ] Graphiques avec plotters-rs
- [ ] Filtres et tableaux croisés
- [ ] Import/Export Excel natif
- [ ] Mode collaboratif avec WebRTC
- [ ] Persistance avec IndexedDB

## Licence

MIT