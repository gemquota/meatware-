pub mod platform;
pub mod research;
#[derive(Clone, Debug, PartialEq)]
pub enum Error { InvalidDimensions, InvalidDiffusion, InvalidValue, InvalidLaw, OutOfBounds }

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
    /// Central-difference gradient with periodic boundaries.
    pub fn gradient(&self,x:usize,y:usize)->Result<(f64,f64),Error>{
        self.index(x,y)?;
        let gx=(self.get((x+1)%self.width,y)?-self.get((x+self.width-1)%self.width,y)?)*0.5;
        let gy=(self.get(x,(y+1)%self.height)?-self.get(x,(y+self.height-1)%self.height)?)*0.5;
        Ok((gx,gy))
    }
    pub fn flux(&self,x:usize,y:usize,mobility:f64)->Result<(f64,f64),Error>{
        if !mobility.is_finite() || mobility<0.0 { return Err(Error::InvalidValue); }
        let (gx,gy)=self.gradient(x,y)?; Ok((-mobility*gx,-mobility*gy))
    }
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


/// Named collection of independent scalar fields with shared dimensions.
#[derive(Clone, Debug, Default)]
pub struct FieldSet { fields: Vec<(String, ScalarField)> }
#[derive(Clone, Debug, PartialEq)]
pub struct FieldDiagnostics { pub total: f64, pub mean: f64, pub minimum: f64, pub maximum: f64 }
impl FieldSet {
    pub fn new() -> Self { Self::default() }
    pub fn add_field(&mut self, name: impl Into<String>, field: ScalarField) -> Result<usize, Error> {
        let name=name.into();
        if name.trim().is_empty() || self.fields.iter().any(|(n,_)| n==&name) { return Err(Error::InvalidValue); }
        if let Some((_, first))=self.fields.first() {
            if first.dimensions()!=field.dimensions() { return Err(Error::InvalidDimensions); }
        }
        self.fields.push((name,field)); Ok(self.fields.len()-1)
    }
    pub fn len(&self)->usize { self.fields.len() }
    pub fn is_empty(&self)->bool { self.fields.is_empty() }
    pub fn name(&self,index:usize)->Option<&str> { self.fields.get(index).map(|(n,_)| n.as_str()) }
    pub fn field(&self,index:usize)->Option<&ScalarField> { self.fields.get(index).map(|(_,f)| f) }
    pub fn field_mut(&mut self,index:usize)->Option<&mut ScalarField> { self.fields.get_mut(index).map(|(_,f)| f) }
    pub fn diagnostics(&self,index:usize)->Option<FieldDiagnostics> {
        let f=self.field(index)?; let total=f.total();
        let minimum=f.values.iter().copied().fold(f64::INFINITY,f64::min);
        let maximum=f.values.iter().copied().fold(f64::NEG_INFINITY,f64::max);
        Some(FieldDiagnostics { total, mean:total/f.values.len() as f64, minimum, maximum })
    }
}

/// Nonlinear constitutive relation mapping a field gradient to a scalar flux.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PowerLaw {
    pub mobility: f64,
    /// Positive exponent: 1 is linear; values above 1 are shear-thickening.
    pub exponent: f64,
}
impl PowerLaw {
    pub fn flux(&self, gradient: f64) -> Result<f64, Error> {
        if !self.mobility.is_finite() || self.mobility < 0.0 ||
            !self.exponent.is_finite() || self.exponent <= 0.0 || self.exponent > 8.0 ||
            !gradient.is_finite() {
            return Err(Error::InvalidLaw);
        }
        let magnitude=self.mobility * gradient.abs().powf(self.exponent);
        let flux= -gradient.signum() * magnitude;
        if flux.is_finite() { Ok(flux) } else { Err(Error::InvalidLaw) }
    }
}

/// Two coupled fields with Gray-Scott-style local reaction and periodic diffusion.
/// This is a numerical experiment, not a biological model.
#[derive(Clone, Debug)]
pub struct ReactionDiffusion {
    pub a: ScalarField,
    pub b: ScalarField,
    pub feed: f64,
    pub kill: f64,
    pub diffusion_a: f64,
    pub diffusion_b: f64,
    /// Positive integer exponent in the nonlinear A * B^order reaction term.
    pub reaction_order: u32,
    /// Nonnegative multiplier applied to the local reaction rate.
    pub reaction_rate: f64,
}
impl ReactionDiffusion {
    pub fn new(width: usize, height: usize) -> Result<Self, Error> {
        let mut a = ScalarField::new(width, height, 1.0)?;
        let mut b = ScalarField::new(width, height, 0.0)?;
        let (cx, cy) = (width / 2, height / 2);
        for y in cy.saturating_sub(4)..=(cy + 4).min(height - 1) {
            for x in cx.saturating_sub(4)..=(cx + 4).min(width - 1) {
                a.set(x, y, 0.5)?;
                b.set(x, y, 0.25)?;
            }
        }
        Ok(Self { a, b, feed: 0.035, kill: 0.062, diffusion_a: 1.0, diffusion_b: 0.5, reaction_order: 2, reaction_rate: 1.0 })
    }
    pub fn step(&mut self, dt: f64) -> Result<(), Error> {
        if !dt.is_finite() || dt <= 0.0 || self.feed < 0.0 || self.kill < 0.0 ||
            !self.feed.is_finite() || !self.kill.is_finite() ||
            !self.diffusion_a.is_finite() || !self.diffusion_b.is_finite() ||
            !self.reaction_rate.is_finite() || self.reaction_rate < 0.0 ||
            self.reaction_order == 0 || self.reaction_order > 8 ||
            self.diffusion_a * dt > 0.25 || self.diffusion_b * dt > 0.25 {
            return Err(Error::InvalidDiffusion);
        }
        let (w, h) = self.a.dimensions();
        let mut next_a = self.a.clone();
        let mut next_b = self.b.clone();
        for y in 0..h { for x in 0..w {
            let av = self.a.get(x,y)?;
            let bv = self.b.get(x,y)?;
            let lap_a = self.laplacian(&self.a,x,y)?;
            let lap_b = self.laplacian(&self.b,x,y)?;
            let reaction = self.reaction_rate * av * bv.powi(self.reaction_order as i32);
            let na = (av + dt * (self.diffusion_a * lap_a - reaction + self.feed * (1.0-av))).clamp(0.0,1.0);
            let nb = (bv + dt * (self.diffusion_b * lap_b + reaction - (self.kill+self.feed)*bv)).clamp(0.0,1.0);
            next_a.set(x,y,na)?;
            next_b.set(x,y,nb)?;
        }}
        self.a = next_a; self.b = next_b; Ok(())
    }
    fn laplacian(&self, field: &ScalarField, x: usize, y: usize) -> Result<f64, Error> {
        let (w,h) = field.dimensions();
        let c = field.get(x,y)?;
        Ok(field.get((x+w-1)%w,y)? + field.get((x+1)%w,y)? +
           field.get(x,(y+h-1)%h)? + field.get(x,(y+1)%h)? - 4.0*c)
    }
    pub fn total_b(&self) -> f64 { self.b.total() }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn constitutive_power_law_maps_gradient_to_signed_flux(){
        let linear=PowerLaw { mobility:2.0,exponent:1.0 };
        assert_eq!(linear.flux(3.0).unwrap(),-6.0);
        assert_eq!(linear.flux(-3.0).unwrap(),6.0);
        let nonlinear=PowerLaw { mobility:2.0,exponent:2.0 };
        assert_eq!(nonlinear.flux(3.0).unwrap(),-18.0);
        assert_eq!(nonlinear.flux(0.0).unwrap(),0.0);
    }
    #[test]fn constitutive_law_rejects_invalid_parameters_and_overflow(){
        assert_eq!(PowerLaw { mobility:-1.0,exponent:1.0 }.flux(1.0),Err(Error::InvalidLaw));
        assert_eq!(PowerLaw { mobility:1.0,exponent:0.0 }.flux(1.0),Err(Error::InvalidLaw));
        assert_eq!(PowerLaw { mobility:f64::MAX,exponent:8.0 }.flux(100.0),Err(Error::InvalidLaw));
    }
    #[test]fn reaction_kinetics_are_configurable_and_validated(){
        let mut slow=ReactionDiffusion::new(16,16).unwrap();
        let mut fast=slow.clone();
        slow.reaction_rate=0.25;
        fast.reaction_rate=2.0;
        slow.step(0.1).unwrap(); fast.step(0.1).unwrap();
        assert_ne!(slow.total_b(),fast.total_b());
        let mut invalid=ReactionDiffusion::new(8,8).unwrap();
        invalid.reaction_order=0;
        let before=invalid.total_b();
        assert_eq!(invalid.step(0.1),Err(Error::InvalidDiffusion));
        assert_eq!(invalid.total_b(),before);
    }
    #[test]fn gradient_and_flux_follow_periodic_field_slope(){
        let mut f=ScalarField::new(5,5,0.0).unwrap();
        for y in 0..5 { for x in 0..5 { f.set(x,y,x as f64).unwrap(); } }
        let (gx,gy)=f.gradient(2,2).unwrap(); assert_eq!(gx,1.0); assert_eq!(gy,0.0);
        let (fx,fy)=f.flux(2,2,2.0).unwrap(); assert_eq!(fx,-2.0); assert_eq!(fy,0.0);
    }
    #[test]fn gradient_rejects_out_of_bounds_and_invalid_mobility(){
        let f=ScalarField::new(3,3,0.0).unwrap();
        assert_eq!(f.gradient(3,0),Err(Error::OutOfBounds));
        assert_eq!(f.flux(0,0,f64::NAN),Err(Error::InvalidValue));
    }
    #[test]fn field_set_tracks_multiple_independent_fields(){
        let mut fields=FieldSet::new();
        let mut temperature=ScalarField::new(4,4,18.0).unwrap(); temperature.set(1,1,24.0).unwrap();
        let nutrients=ScalarField::new(4,4,0.25).unwrap();
        assert_eq!(fields.add_field("temperature",temperature).unwrap(),0);
        assert_eq!(fields.add_field("nutrients",nutrients).unwrap(),1);
        assert_eq!(fields.name(0),Some("temperature")); assert_eq!(fields.name(1),Some("nutrients"));
        let d=fields.diagnostics(0).unwrap(); assert_eq!(d.maximum,24.0); assert_eq!(d.minimum,18.0);
        assert_eq!(fields.diagnostics(1).unwrap().mean,0.25);
    }
    #[test]fn field_set_rejects_duplicate_names_and_mismatched_dimensions(){
        let mut fields=FieldSet::new(); fields.add_field("a",ScalarField::new(4,4,0.0).unwrap()).unwrap();
        assert_eq!(fields.add_field("a",ScalarField::new(4,4,1.0).unwrap()),Err(Error::InvalidValue));
        assert_eq!(fields.add_field("b",ScalarField::new(2,4,1.0).unwrap()),Err(Error::InvalidDimensions));
    }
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

    #[test] fn reaction_diffusion_advances_bounded_fields() {
        let mut sim = ReactionDiffusion::new(24, 24).unwrap();
        let before = sim.total_b();
        sim.step(0.2).unwrap();
        assert_ne!(sim.total_b(), before);
        assert!(sim.a.values.iter().chain(sim.b.values.iter()).all(|v| v.is_finite() && *v >= 0.0 && *v <= 1.0));
    }
    #[test] fn reaction_diffusion_rejects_unstable_step_without_mutation() {
        let mut sim = ReactionDiffusion::new(12, 12).unwrap();
        let before = sim.total_b();
        assert_eq!(sim.step(1.0), Err(Error::InvalidDiffusion));
        assert_eq!(sim.total_b(), before);
    }

}
