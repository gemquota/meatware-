//! Field-first research primitives for milestones 006–009.
use crate::{ScalarField, Error};

#[derive(Clone, Debug, PartialEq)]
pub struct FieldCheckpoint { width:usize, height:usize, values:Vec<f64>, pub step:u64 }
impl FieldCheckpoint {
    pub fn capture(field:&ScalarField,step:u64)->Self{let (width,height)=field.dimensions();let mut values=Vec::with_capacity(width*height);for y in 0..height{for x in 0..width{values.push(field.get(x,y).expect("bounded checkpoint coordinate"));}}Self{width,height,values,step}}
    pub fn restore(&self)->Result<ScalarField,Error>{let mut field=ScalarField::new(self.width,self.height,0.0)?;for (i,value) in self.values.iter().enumerate(){field.set(i%self.width,i/self.width,*value)?;}Ok(field)}
    pub fn dimensions(&self)->(usize,usize){(self.width,self.height)}
    pub fn values(&self)->&[f64]{&self.values}
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EdgeMode { Periodic, Reflective }
pub fn diffuse_with_edges(field:&mut ScalarField,diffusion:f64,dt:f64,edges:EdgeMode)->Result<(),Error>{
    if !diffusion.is_finite()||!dt.is_finite()||diffusion<0.0||dt<0.0||diffusion*dt>0.25{return Err(Error::InvalidDiffusion)}
    let (w,h)=field.dimensions();let mut next=field.clone();let a=diffusion*dt;
    let sample=|x:isize,y:isize|->Result<f64,Error>{
        let map=|v:isize,n:usize|->usize{match edges{EdgeMode::Periodic=>v.rem_euclid(n as isize) as usize,EdgeMode::Reflective=>v.clamp(0,n as isize-1) as usize}};
        field.get(map(x,w),map(y,h))
    };
    for y in 0..h{for x in 0..w{let c=field.get(x,y)?;let lap=sample(x as isize-1,y as isize)?+sample(x as isize+1,y as isize)?+sample(x as isize,y as isize-1)?+sample(x as isize,y as isize+1)?-4.0*c;next.set(x,y,c+a*lap)?;}}
    *field=next;Ok(())
}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct MassAudit { pub initial:f64,pub sources:f64,pub sinks:f64,pub final_mass:f64,pub residual:f64 }
impl MassAudit {
    pub fn new(initial:f64,sources:f64,sinks:f64,final_mass:f64)->Result<Self,Error>{
        if [initial,sources,sinks,final_mass].iter().any(|v|!v.is_finite()||*v<0.0){return Err(Error::InvalidValue)}
        let residual=final_mass-(initial+sources-sinks);
        Ok(Self{initial,sources,sinks,final_mass,residual})
    }
    pub fn is_balanced(&self,tolerance:f64)->bool{tolerance.is_finite()&&tolerance>=0.0&&self.residual.abs()<=tolerance}
}

#[derive(Clone,Debug,PartialEq)]
pub struct Pattern { pub width:usize,pub height:usize,pub active:Vec<bool>,pub generation:u64 }
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum PatternError { InvalidDimensions, InvalidState }
impl Pattern {
    pub fn new(width:usize,height:usize,active:Vec<bool>)->Result<Self,PatternError>{if width==0||height==0||width.checked_mul(height)!=Some(active.len()){return Err(PatternError::InvalidDimensions)}Ok(Self{width,height,active,generation:0})}
    pub fn advance(&mut self,threshold:u8)->Result<(),PatternError>{
        if threshold==0||threshold>4{return Err(PatternError::InvalidState)}
        let mut next=self.active.clone();
        for y in 0..self.height{for x in 0..self.width{let i=y*self.width+x;if self.active[i]{continue}let mut count=0;for (dx,dy) in [(-1isize,0isize),(1,0),(0,-1),(0,1)]{let nx=(x as isize+dx).rem_euclid(self.width as isize) as usize;let ny=(y as isize+dy).rem_euclid(self.height as isize) as usize;if self.active[ny*self.width+nx]{count+=1}}if count>=threshold{next[i]=true}}}
        self.active=next;self.generation=self.generation.checked_add(1).ok_or(PatternError::InvalidState)?;Ok(())
    }
    pub fn population(&self)->usize{self.active.iter().filter(|v|**v).count()}
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn checkpoint_round_trip_preserves_field_and_step(){let mut f=ScalarField::new(3,2,0.0).unwrap();f.set(2,1,4.5).unwrap();let c=FieldCheckpoint::capture(&f,91);let restored=c.restore().unwrap();assert_eq!(c.step,91);assert_eq!(restored.get(2,1).unwrap(),4.5);assert_eq!(c.dimensions(),(3,2));}
 #[test]fn reflective_and_periodic_edges_are_explicit_and_finite(){let mut a=ScalarField::new(3,3,0.0).unwrap();a.set(0,1,1.0).unwrap();let mut b=a.clone();diffuse_with_edges(&mut a,0.2,0.5,EdgeMode::Periodic).unwrap();diffuse_with_edges(&mut b,0.2,0.5,EdgeMode::Reflective).unwrap();assert_ne!(a.get(2,1).unwrap(),b.get(2,1).unwrap());}
 #[test]fn mass_audit_accounts_for_sources_and_sinks(){let a=MassAudit::new(10.0,4.0,3.0,11.0).unwrap();assert!(a.is_balanced(1e-12));let b=MassAudit::new(10.0,4.0,3.0,11.5).unwrap();assert!(!b.is_balanced(0.1));}
 #[test]fn pattern_propagation_is_deterministic_and_generation_counted(){let mut p=Pattern::new(5,5,{let mut v=vec![false;25];v[12]=true;v}).unwrap();p.advance(1).unwrap();assert_eq!(p.generation,1);assert_eq!(p.population(),5);let mut q=p.clone();p.advance(2).unwrap();q.advance(2).unwrap();assert_eq!(p,q);}
}
