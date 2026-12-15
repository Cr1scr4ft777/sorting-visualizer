pub struct Ordenador;

impl Ordenador{
    
    pub fn bubble_sort(vec:&mut [i128]){
        let n = vec.len();
        if n<=1 {return;}
        for i in 0..n {
            for j in 0..n-i-1 {
                if vec[j] > vec[j + 1] {
                    vec.swap(j, j+1);
                }
            }
        }

    }

    pub fn insertion_sort(v:&mut [i128]) {
        let n = v.len();
        if n<=1 {return;}

        for i in 0..n {
            let key = v[i];
            let mut j = i;
            while j > 0 && v[j - 1] > key {
                v[j] = v[j-1];
                j-=1;
            }
            v[j] = key;
        }
    }

    pub fn selection_sort(v:&mut [i128]) {
        let n = v.len();
        for i in 0..n {
            let mut min_indice = i;
            for j in min_indice+1..n {
                if v[j] < v[min_indice] {
                    min_indice = j;
                }
            }
            v.swap(i,min_indice);
        }
    }

    pub fn merge_sort(v:&mut [i128]) {
        let n = v.len();
        if n <= 1 {
            return;
        }

        Self::merge_sort_rec(v,0,n-1);
    }

    fn merge_sort_rec(v:&mut [i128],p:usize,r:usize) {
        if p<r {
            let q:usize = p + (r-p) / 2;
            Self::merge_sort_rec(v,p,q);
            Self::merge_sort_rec(v,q+1,r);
            Self::merge(v,p,q,r);
        }
    }

    fn merge(v:&mut [i128],p:usize,q:usize,r:usize) {
        let a = v[p..=q].to_vec();
        let b = v[q+1..=r].to_vec();

        let mut c = p; 
        let mut i = 0;
        let mut j = 0;

        let a_n = a.len(); let b_n = b.len();

        while i < a_n && j < b_n {
            if a[i] <= b[j] {
                v[c] = a[i];
                i += 1;
            } else {
                v[c] = b[j];
                j += 1;
            }
            c += 1;
        }

        while i < a_n {
            v[c] = a[i];
            i+=1;
            c+=1;
        }

        while j < b_n {
            v[c] = b[j];
            j+=1;
            c+=1;
        }
    }

    pub fn quick_sort(v:&mut [i128]) {
        let n = v.len();
        if n <= 1 {
            return;
        }
        Self::quick_sort_rec(v,0,n-1);
    }

    fn quick_sort_rec(v:&mut [i128],p:usize,r:usize) {
        if p<r {
            let pi:usize = Self::partition(v,p,r);

            if pi > p {Self::quick_sort_rec(v,p,pi - 1);}
            
            Self::quick_sort_rec(v,pi+1,r);
        }
    }

    fn partition(v: &mut [i128],p:usize,r:usize) -> usize {
        let pivot = v[r];

        let mut i = p;

        for j in p..r {
            if v[j] < pivot {
                v.swap(i,j);
                i+=1;
            }
        }

        v.swap(i,r);

        i
    }

    pub fn heap_sort(v: &mut [i128]) {
        let n = v.len();

        for i in (0..n/2-1).rev() {
            Self::heapfy(v,n,i);
        }

        for i in (0..n).rev() {
            v.swap(0, i);
            Self::heapfy(v, i, 0);
        }
    }

    fn heapfy(v:&mut [i128], n:usize,mut i:usize){
        loop {
            let mut largest = i;
            let left = 2*i +1;
            let right = 2*i +2;

            if left < n && v[left] > v[largest] {largest = left}
            
            if right < n && v[right] > v[largest] {largest = right}
            
            if largest == i {break;}

            v.swap(i, largest);
            i = largest;
        }
    }
}
