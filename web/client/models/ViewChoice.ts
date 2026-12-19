export interface ViewChoice {
  mode: 'icons' | 'list' | 'details' | 'tiles' | 'content' | 'columns' | 'gallery'
  sortKey: 'name' | 'modified' | 'kind' | 'size'
  sortUp: boolean
  groupKey: 'none' | 'modified' | 'kind' | 'size'
  showHidden: boolean
}
