#[derive(Clone, Debug, PartialEq)]
pub enum Error { InvalidDimensions, InvalidDiffusion, InvalidValue, OutOfBounds }

#[derive(Clone, Debug)]
pub struct ScalarField { width: usize, height: usize, values: Vec<f64> }
impl ScalarField {
    pub fn new(width: usize, height: usize, initial: f64) -> Result<Self, Error> {
        if width == 0 || height == 0 || !initial.is_finite() { return Err(Error::InvalidDimensions); }
        Ok(Self { width, height, values: vec![initial; width * height] })
    }
    fn index(&self,x:usize,y:usize)->Result<usize,Error>{
        if x>=self.width || y>=self.height { Err(Error::OutOfBounds) } else { Ok(y*self.width+x) }
    }
    pub fn get(&self,x:usize,y:usize)->Result<f64,Error>{ Ok(self.values[self.index(x,y)?]) }
    pub fn set(&mut self,x:usize,y:usize,v:f64)->Result<(),Error>{
        if !v.is_finite(){return Err(Error::InvalidValue)}
        let i=self.index(x,y)?; self.values[i]=v; Ok(())
    }
    pub fn dimensions(&self)->(usize,usize){(self.width,self.height)}
    pub fn total(&self)->f64{self.values.iter().sum()}
    pub fn mean(&self)->f64{self.total()/self.values.len() as f64}
    /// Periodic-boundary explicit diffusion. Stability bound: diffusion * dt <= 1/4.
    pub fn diffuse(&mut self,diffusion:f64,dt:f64)->Result<(),Error>{
        if !diffusion.is_finite()||!dt.is_finite()||diffusion<0.0||dt<0.0||diffusion*dt>0.25{
            return Err(Error::InvalidDiffusion)
        }
        let a=diffusion*dt; let mut next=self.values.clone();
        for y in 0..self.height { for x in 0..self.width {
            let i=y*self.width+x;
            let l=y*self.width+(x+self.width-1)%self.width;
            let r=y*self.width+(x+1)%self.width;
            let u=((y+self.height-1)%self.height)*self.width+x;
            let d=((y+1)%self.height)*self.width+x;
            next[i]=self.values[i]+a*(self.values[l]+self.values[r]+self.values[u]+self.values[d]-4.0*self.values[i]);
        }}
        self.values=next; Ok(())
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn periodic_diffusion_conserves_total(){
        let mut f=ScalarField::new(8,8,0.0).unwrap(); f.set(3,3,1.0).unwrap(); let before=f.total();
        f.diffuse(0.2,0.5).unwrap(); assert!((f.total()-before).abs()<1e-12);
    }
    #[test]fn diffusion_spreads_peak(){
        let mut f=ScalarField::new(8,8,0.0).unwrap(); f.set(3,3,1.0).unwrap(); f.diffuse(0.2,0.5).unwrap();
        assert!(f.get(3,3).unwrap()<1.0); assert!(f.get(3,2).unwrap()>0.0);
    }
    #[test]fn unstable_step_rejected(){
        let mut f=ScalarField::new(2,2,0.0).unwrap(); assert_eq!(f.diffuse(1.0,1.0),Err(Error::InvalidDiffusion));
    }
}
